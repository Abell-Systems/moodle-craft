# Quiz window: attempts, opening and closing dates

Date: 2026-12-24. Status: draft, waiting for approval. Follows `2026-12-24-exam-integrity-design.md`.

## Why

A graded quiz is open forever and gives two attempts. An exam needs a window (opens, closes) and usually one attempt, so the random draw and the time limit mean something. Claude proposes, the teacher reviews; no forms.

## Goals

- Per module with a graded quiz: optional `quiz_open`, `quiz_close` (date and time) and `quiz_attempts` (1 to 5).
- Defaults unchanged when absent: no dates, two attempts, highest grade counts.
- The review shows dates and attempts in Spanish, in the teacher's local clock.

## Non-goals

- No per-student exceptions, no password, no browser lockdown.
- Practice quizzes keep unlimited attempts and no dates.
- No time zone database: the teacher's offset travels with the date.

## Decisions (my calls)

- **Format:** TOML date-time with an offset, `2027-01-20T09:00:00+01:00`. Claude must ask the teacher for date and time and write the offset of her country on that date (Spain: +01:00 in winter, +02:00 in summer). The reader converts to the Unix seconds Moodle stores. A date-time without offset is an error with a Spanish message, so nobody gets an exam an hour off by accident.
- **Closing:** Moodle `overduehandling = autosubmit` so an attempt open at closing time is submitted instead of lost.
- **Audit:** error when close is not after open; warning when the window is shorter than the time limit (nobody could finish) or when close is in the past.
- **Attempts:** more than one attempt is allowed, but with `quiz_draw` each attempt draws again; the review says the highest grade counts.

## Approaches

- A (chosen): fields in the course draft, offset in the date. Smallest, safe defaults.
- B: dates in the window with a date picker. Rejected: forms are not planned.
- C: UTC only. Rejected: the teacher would have to convert hours.

## Left to the builder

Date to Unix-seconds code (no new dependency; days-from-civil is enough), exact Spanish wording of messages, how the review prints the local time, tests per part, a restore check in local Moodle (open, closed and one-attempt behaviour).
