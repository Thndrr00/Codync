# Saved roster views

A saved view names a roster filter for one device: a status (`all`, `unread`, `attention`, `working` or `pinned`)
plus an optional model, section or computer. `rosterViews` returns each view with a `count` of the bots it matches
on that computer right now; the desktop merges the rows by id and adds the counts of every computer shown.

## Host methods

- `rosterViews`: the authenticated device's views, each with its live `count`.
- `saveRosterView {view}`: adds or replaces by `id` (the desktop supplies one id to every computer, so saving is
  the same view everywhere). Names are 1–40 characters; a device keeps at most 20.
- `deleteRosterView {id}`: removes one from the device.

A view whose `computerId` names another computer counts zero on this host. Views live in the host `kv` table,
keyed by the device, like saved searches; they never change bots or roster order.

## Clients

- **Desktop:** the roster's **Views** button lists the device's views with their badges and a form that starts
  from the current filter, model, section and computer.
- **iPhone:** the same button in the roster header opens a sheet with the list and form.
- **Android:** the saved-views chip in the roster controls does the same; its Computer choice includes every
  computer.
- **Terminal:** `V` cycles the saved views, `alt-s` saves the current filter/model/section, and `X` deletes the
  view in use. They are stored beside the other device-only roster preferences.
