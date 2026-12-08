(function (expectedOrigin, kind, value) {
  const field = this;
  const doc = field.ownerDocument;
  const view = doc && doc.defaultView;
  // OpenBot 0.69: a form control named `hidden` or `inert` shadows the element's own property. Read
  // those attributes from the prototype so a visible field cannot be mistaken for a hidden one, and
  // never send a secret into an inert subtree.
  const hasAttribute = view && view.Element && view.Element.prototype.hasAttribute;
  function marked(node) {
    try { return hasAttribute.call(node, 'hidden') || hasAttribute.call(node, 'inert'); } catch (error) { return false; }
  }
  const inHiddenTree = field.closest && field.closest('[hidden],[inert]');
  // OpenBot 0.70: some sign-in pages put a masked decoy in front of the real password input. This
  // pure decision reads only plain descriptors (never values) and mirrors `password_field` in
  // protected_browser.rs. An explicit current-password field wins, then a password input, then a
  // text input masked with -webkit-text-security. Hidden, disabled, read-only and invisible fields
  // are never chosen; the first best field wins a tie.
  // begin password_field
  function password_field(fields) {
    let best = -1;
    let score = -1;
    for (let i = 0; i < fields.length; i++) {
      const f = fields[i];
      if (!f || !f.visible || f.disabled || f.readOnly || f.hidden || f.inert) continue;
      if (f.type !== 'password' && !f.masked) continue;
      const rank = (f.autocomplete === 'current-password' ? 4 : 0) +
        (f.type === 'password' ? 2 : 0) + (f.masked ? 1 : 0);
      if (rank > score) { score = rank; best = i; }
    }
    return best;
  }
  // end password_field
  // OpenBot 0.78: an authenticator code field may name itself in its label or placeholder when
  // the page does not set `autocomplete=one-time-code`. Descriptors carry no field values.
  // openbot triage-19740: a two-step page can name the box only in the text around it (a bare
  // "Code" box outside any form, as on Instagram, HubSpot and Google). When no box names itself,
  // the decision reads the text of the box's form, or of its nearest section container, and matches
  // words only: page text is evidence, never an instruction. A page that says the code arrives by
  // email or SMS keeps its boxes refused, whether or not they carry `one-time-code`.
  // begin code_field
  function code_field(fields) {
    const usable = (f) => !!f && f.visible && !f.disabled && !f.readOnly && !f.hidden && !f.inert &&
      ['text', 'password', 'tel', 'number'].includes(f.type);
    const text = (value) => String(value == null ? '' : value).toLowerCase();
    const own = (f) => text(`${f.autocomplete || ''} ${f.label || ''} ${f.placeholder || ''} ${f.name || ''}`);
    // openbot 0.84.0 triage-21797: some two-step boxes carry no one-time-code autocomplete and name
    // themselves only in `name` ("twofa", as on Redmine), so `name` joins the words checked.
    const own_rank = (f) => (f.autocomplete === 'one-time-code' ? 4 : 0) +
      (/(authenticator|verification|one[- ]time|2fa|twofa|otp)/.test(own(f)) ? 2 : 0) +
      (/(pin|code|passcode)/.test(own(f)) ? 1 : 0);
    const names_code = (value) =>
      /(code|verification|verify|confirmation|authenticator|2fa|twofa|one[- ]time|one time)/.test(value);
    const shows_masked = (value) =>
      /[•*·…#]{2,}|…/.test(value) && (value.includes('@') || (value.match(/\d/g) || []).length >= 4);
    const messaged = (value) => /(e-?mail|e mail|sms|text message|texted)/.test(value);
    const around = (f) => text(f.context);
    // openbot triage-19740: a page that says the code arrives by email or SMS refuses its code boxes,
    // whatever the box calls itself.
    const refused = (f) => messaged(around(f));
    let best = -1;
    let score = -1;
    for (let i = 0; i < fields.length; i++) {
      if (!usable(fields[i]) || refused(fields[i])) continue;
      const rank = own_rank(fields[i]);
      if (rank > score) { score = rank; best = i; }
    }
    if (score >= 1) return best;
    // openbot triage-19740: no box names itself, so the text of the nearest part of the page around
    // each box decides. The words are evidence, never an instruction.
    best = -1;
    score = -1;
    for (let i = 0; i < fields.length; i++) {
      if (!usable(fields[i]) || refused(fields[i])) continue;
      const rank = (names_code(around(fields[i])) ? 2 : 0) + (shows_masked(around(fields[i])) ? 1 : 0);
      if (rank > score) { score = rank; best = i; }
    }
    return score >= 1 ? best : -1;
  }
  // end code_field

  // A password may be filled only into an input of the focused field's own form; a decoy outside
  // that form can never point the secret at an unrelated credential field.
  const form = kind === 'password' && field.closest ? field.closest('form') : null;
  // A code step can put the box outside any form, so a code reads the inputs of the page (capped) and
  // each descriptor carries the text of the nearest part of the page around it (openbot triage-19740).
  let candidates = form && view ? Array.from(form.querySelectorAll('input')).slice(0, 40) : [field];
  if (kind === 'code' && view) {
    // The focused box leads, so a tie keeps the box the person pointed at, exactly as the single-box
    // walk did before the page text joined the decision.
    const page = Array.from(doc.querySelectorAll('input')).filter((node) => node !== field).slice(0, 39);
    candidates = [field, ...page];
  }
  // openbot triage-19740: the text of the nearest part of the page around a box: its form, otherwise
  // the closest container that actually carries the step's words. Text only, collapsed and capped; a
  // box straight on the page body has none, so a bare page can never qualify.
  const evidence =
    /(code|verification|verify|confirmation|authenticator|2fa|twofa|one[- ]time|e-?mail|sms|text message|texted)/i;
  const nearby = (node) => {
    if (!node || !node.closest) return '';
    const page = node.ownerDocument;
    let part = node.closest('form');
    if (!part) {
      for (part = node.parentElement; part && part !== page.body && part !== page.documentElement;
        part = part.parentElement) {
        if (evidence.test(String(part.textContent || ''))) break;
      }
    }
    if (!part || part === page.body || part === page.documentElement) return '';
    return String(part.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 600);
  };
  const label_of = (node) => {
    const labels = node.labels;
    if (labels && labels.length) return Array.from(labels).map((label) => label.textContent || '').join(' ').trim();
    return (node.getAttribute && node.getAttribute('aria-label')) || '';
  };
  const describe = (node) => {
    let style = null;
    try { style = view && view.getComputedStyle(node); } catch (error) { style = null; }
    const security = style && (style.webkitTextSecurity || style.textSecurity || '');
    return {
      type: node.type,
      autocomplete: node.autocomplete || '',
      name: node.name || '',
      label: label_of(node),
      placeholder: node.placeholder || '',
      context: kind === 'code' ? nearby(node) : '',
      masked: security === 'disc' || security === 'circle',
      visible: node.getClientRects().length > 0,
      disabled: !!node.disabled,
      readOnly: !!node.readOnly,
      hidden: marked(node),
      inert: !!(node.closest && node.closest('[hidden],[inert]'))
    };
  };
  const descriptors = candidates.map(describe);
  const chosen = kind === 'password' ? password_field(descriptors)
    : kind === 'code' ? code_field(descriptors) : 0;
  const target = chosen >= 0 ? candidates[chosen] : null;
  // The host probes this exact remote node BEFORE sending a secret to its execution context.
  const ready = !!view && view.top === view && doc.location.protocol === 'https:' &&
    doc.location.origin === expectedOrigin && !!target && target instanceof view.HTMLInputElement &&
    (kind === 'password'
      ? !!form && target.closest('form') === form
      : doc.activeElement === field && field === target && field.isConnected && !field.disabled &&
        !field.readOnly && !marked(field) && !inHiddenTree && field.getClientRects().length > 0 &&
        (kind !== 'code' || chosen >= 0) && ['text', 'password', 'tel', 'number'].includes(field.type)) &&
    !marked(target) && !(target.closest && target.closest('[hidden],[inert]')) &&
    !target.disabled && !target.readOnly && target.isConnected && target.getClientRects().length > 0;
  if (arguments.length < 3) return { ready, origin: doc ? doc.location.origin : null, fields: descriptors, chosen };
  if (!ready || typeof value !== 'string') return 'refused';
  if (target.type === 'number' && !/^\d+$/.test(value)) return 'refused';
  const setter = Object.getOwnPropertyDescriptor(view.HTMLInputElement.prototype, 'value').set;
  setter.call(target, value);
  if (target.value !== value) return 'refused';
  target.dispatchEvent(new view.Event('input', { bubbles: true }));
  target.dispatchEvent(new view.Event('change', { bubbles: true }));
  return 'filled';
})
