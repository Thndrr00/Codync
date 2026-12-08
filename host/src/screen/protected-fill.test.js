const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

// Run with `node --test host/src/screen/protected-fill.test.js`. The fill script is one CDP
// function expression, so the pure selector is extracted between its markers and evaluated alone.
const source = fs.readFileSync(path.join(__dirname, 'protected-fill.js'), 'utf8');
const begin = '// begin password_field';
const end = '// end password_field';
const from = source.indexOf(begin);
const to = source.indexOf(end);
assert.ok(from >= 0 && to > from, 'the pure selector is marked in the fill script');
const password_field = new Function(`return (${source.slice(from + begin.length, to).trim()});`)();
const cb = '// begin code_field';
const ce = '// end code_field';
const cfrom = source.indexOf(cb);
const cto = source.indexOf(ce);
assert.ok(cfrom >= 0 && cto > cfrom, 'the pure code selector is marked in the fill script');
const code_field = new Function(`return (${source.slice(cfrom + cb.length, cto).trim()});`)();

const field = (type, autocomplete, masked) => ({
  type, autocomplete, masked, visible: true, disabled: false, readOnly: false, hidden: false, inert: false,
});

test('a real password input wins over a masked decoy', () => {
  assert.equal(password_field([field('text', 'off', true), field('password', '', false)]), 1);
  assert.equal(password_field([field('password', '', false), field('text', 'off', true)]), 0);
});

test('an explicit current-password field wins, and ties keep the first', () => {
  assert.equal(
    password_field([field('password', '', false), field('password', 'current-password', false)]),
    1,
  );
  assert.equal(
    password_field([field('password', 'current-password', false), field('text', 'off', true)]),
    0,
  );
  assert.equal(
    password_field([field('text', 'off', true), field('password', 'current-password', false)]),
    1,
  );
});

test('an authenticator code field is found by its label or placeholder', () => {
  const otp = { ...field('text', 'off', false), label: 'Verification code', placeholder: '' };
  assert.equal(code_field([field('text', 'off', false), otp]), 1);
  assert.equal(code_field([{ ...field('text', 'one-time-code', false) }]), 0);
  assert.equal(code_field([field('text', 'off', false)]), -1, 'an ordinary text field is not a code field');
  assert.equal(code_field([{ ...otp, hidden: true }]), -1);
});

test('a two-step box named twofa is a code field', () => {
  // openbot 0.84.0 triage-21797: Redmine names its box "twofa_code" and labels it "Code".
  const redmine = { ...field('text', 'off', false), name: 'twofa_code', label: 'Code' };
  assert.equal(code_field([redmine]), 0);
  const sms = { ...field('text', 'off', false), name: 'twofa_sms', label: 'SMS code' };
  assert.equal(code_field([{ ...field('text', 'off', false), name: 'twofa_choice' }]), 0, 'twofa alone ranks');
  assert.equal(code_field([sms]), 0, 'an SMS box keeps ranking as a code field here');
});

test('plain text, hidden, disabled and read-only inputs are never chosen', () => {
  assert.equal(password_field([field('text', 'off', false)]), -1);
  assert.equal(password_field([]), -1);
  assert.equal(password_field([{ ...field('password', 'current-password', false), visible: false }]), -1);
  assert.equal(password_field([{ ...field('text', 'off', true), disabled: true }]), -1);
  assert.equal(password_field([{ ...field('text', 'off', true), readOnly: true }]), -1);
  assert.equal(password_field([{ ...field('text', 'off', true), hidden: true }]), -1);
});

// openbot triage-19740: a two-step page can name the box only in the text around it, outside any
// form. The page text decides then, and a page that sends the code by email or SMS still refuses.
test('a box named only Code on a verification page is found', () => {
  const lone = { ...field('text', 'off', false), label: 'Code', placeholder: '' };
  assert.equal(code_field([lone]), 0, 'the label Code is enough on its own');
  const unnamed = { ...field('tel', 'off', false), label: '', placeholder: '', context: 'Enter the code from your authenticator app' };
  assert.equal(code_field([unnamed]), 0, 'the page text around an unnamed box names the step');
  const confirmation = { ...field('text', 'off', false), context: 'Verify your sign-in. Check your confirmation code.' };
  assert.equal(code_field([confirmation]), 0);
  const masked = { ...field('text', 'off', false), context: 'Enter the 6-digit code sent to jo•••@example.com' };
  assert.equal(code_field([masked]), 0, 'a masked address around the box names the step');
});

test('a box on a page that sends the code by SMS or email is refused', () => {
  const sms = { ...field('text', 'off', false), label: 'Code', context: 'We sent a code by SMS to your phone' };
  assert.equal(code_field([sms]), -1, 'the surrounding text says SMS, so nothing is filled');
  const mail = { ...field('text', 'off', false), context: 'Enter the verification code we emailed you' };
  assert.equal(code_field([mail]), -1);
  const texted = { ...field('tel', 'off', false), context: 'Check the text message with your code' };
  assert.equal(code_field([texted]), -1);
  assert.equal(
    code_field([{ ...field('text', 'one-time-code', false), label: 'Code', context: 'We sent a code by SMS' }]),
    -1,
    'a delivered-code page still refuses even when the box claims one-time-code',
  );
});

test('a plain login form with no code wording is unchanged', () => {
  const signIn = 'Sign in to your account';
  const email = { ...field('text', 'off', false), label: 'Email', placeholder: '', context: signIn };
  const password = { ...field('password', 'current-password', false), label: 'Password', context: signIn };
  assert.equal(code_field([email, password]), -1);
  assert.equal(code_field([{ ...field('text', 'off', false), name: 'username', context: '' }]), -1);
});

test('an explicit one-time-code box still wins over a page-text box', () => {
  const context = 'Enter the code from your authenticator app';
  const otp = { ...field('text', 'one-time-code', false), label: 'Code', context };
  const plain = { ...field('text', 'off', false), label: 'Code', context };
  assert.equal(code_field([plain, otp]), 1);
  assert.equal(code_field([otp, plain]), 0);
});
