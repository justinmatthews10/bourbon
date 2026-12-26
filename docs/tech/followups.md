# Follow-ups
Known open items the user accepted, so nothing gets forgotten. Delete a line when it's fixed.

## Story 0.1 (accepted 2026-12-26, merged after review round 2)
**Serious**
- [ ] **Back shows the last page after a session ends.** If the session expires or is ended in another tab, this tab's next click goes to `/login`, and Back then shows the stash page with the user's name. Fix before Phase 4, when that page holds the collection. Fix: `.clear_history()` on the login page in `src/http/handlers/session.rs` (tried by the reviewer, works). Add as e2e regression tests: shelf open, session cookie cleared or logged out in another tab, click the app name, land on `/login`, Back. (BUG-7)
- [ ] **Missing test: the wait time in "Too many tries".** Freeze time, fail 5 logins, expect "Try again in 13 seconds" on the sixth. (BUG-8)
- [ ] **Missing test: `keep_form_on_failure` leaves other responses alone.** With `x-inertia: true`: a page visit still returns a page, a good and a bad submit still redirect, a database error returns a bare 500, a failing GET keeps its error page. (BUG-9)

**Small**
- [ ] One visitor guessing for about 29 minutes can use up an account's 100 tries an hour and keep its owner from logging in on a new device. Fix: an hourly limit per visitor and account (about 20), checked first. (SEC-6)
- [ ] Browser tests share the `demo2` login and can trip its limit, failing `bin/check` at random. Fix: one seeded account per test. (BUG-10)
- [ ] "Couldn't reach Bourbon" can be above the visible area on short or zoomed screens. Fix: put it directly above the submit button. (UX-7, QA-7)
- [ ] The focus ring on a field with an error is faint. (UX-8)
- [ ] Keyboard focus leaves the submit button when a request fails. (UX-9)
- [ ] Long login waits are given in seconds, not minutes. (UX-10)
- [ ] The connection message on the stash page touches the heading. (UX-11)
- [ ] Passwords over 72 bytes get "72 bytes" instead of the 64-character message. (QA-5)
- [ ] When the database is down, a page load shows a bare "500 Server Error" with no link. (QA-8)

**To decide**
- Is a 64-character password maximum right? The docs only give the minimum.
- Is an email without a dot, like `a@b`, acceptable?

**Check on real devices before friends join:** iPhone Safari (date picker, on-screen keyboard), a screen reader, and login limits behind the real proxy.

## For later phases
Deleting an account happens in one place: `src/actions/accounts.rs`. Anything new that belongs to a person is deleted there.
- [ ] **Phase 3: keep approved submissions, with the submitter removed.** Test: `story_0_3_keeps_approved_submissions`.
- [ ] **Phase 4: delete the person's bottles, tastings and photos, including the photo files in storage.** Test: `story_0_3_deletes_everything_incl_r2`.
