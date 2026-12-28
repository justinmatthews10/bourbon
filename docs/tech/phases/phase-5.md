# Phase 5 report: your data, and coming soon

Built and reviewed on 2026-12-27 on `phase/5`, approved and merged into `develop` on 2026-12-28, with an update of staging.

## Stories
| Story | What it adds | How it was built |
|---|---|---|
| 6.1 | Download your data (one JSON file, three CSV files), and a login a future phone app can fetch it with | alone, risky |
| 6.2 | "Recommendations: coming soon", reached from "For you" | side by side with 6.1 |
| Follow-up | A question before leaving a half-filled bottle or rating form | with 6.2 |

## Reviews
| Reviewer | Blockers | Majors | Minors | Result |
|---|---|---|---|---|
| Security | 0 | 0 | 2 | fixed |
| Bugs | 0 | 2 | 3 | majors and wording fixed, one minor in `../followups.md` |
| Browser QA | 0 | 3 | 4 | majors and two minors fixed, one documented, one was already a follow-up |

The ones that mattered: two phone logins at the same moment could end each other; after "leave" didn't work out, typed text was no
longer protected; Back dropped a photo that was still sending; a download after the login ended saved the login page as a file; any
website could guess passwords through its visitors' browsers.

Deliberate mistakes in the login code: 14 of the 14 that compiled were caught.

Round 2 looked only at the fixes: all serious findings are fixed, and it found three new minor ones, now fixed too: saving instead of a
slow leave switched the question off, "Added on" didn't say it is UTC, and one new test shared a limit with others. In that round 15
of the 15 deliberate mistakes that compiled were caught. Nobody independent has looked at the fixes for these three. The reviewer's own
failing test is now one of ours, and passes.

## Checks
417 server tests and 606 browser tests pass, with every other step of `bin/check`. Every test named in `../harness.md` 6b for Phase 5 exists.

## Decided for now, not by the user
- The files leave out name, email, date of birth and photos.
- Three CSV files instead of one zip.
- A phone login ends after 90 days, when the password changes or is removed, with "Log out all phones", and with the account.
- People who only use Google can't log in on a phone app yet.
- The navigation says "For you".

## Limits
- 20 phone logins per person; 30 downloads and 60 phone app requests a minute.
- Only a phone app can use `/api`: anything that sends an `Origin` is refused at login. A phone app built as a web page inside a shell sends one, so it would need its own exception.

## Not tested
- A real iPhone: the downloads, and the swipe for Back.
- The CSV files in Excel or Numbers.
- A real backup with the changed list of tables. The script was only checked for typing mistakes.
- A real screen reader.
