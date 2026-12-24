# Exam integrity: fair time, randomised questions, hidden prompt

Date: 2026-12-24. Status: draft, waiting for approval.

## Why

Graded quizzes must resist copying and AI use while staying fair on time. The teacher does no extra work: Claude proposes, she reviews as today. Priority 1 for the product owner.

## Goals

- Each student gets different numbers and a different draw of questions.
- The time limit is short enough that looking things up does not pay, long enough for a slow reader.
- A hidden instruction tells an AI to decline when a student pastes the question text.

## Non-goals / anti-goals

- No forms for the teacher; settings live in the course draft and are shown in the review.
- The hidden text is not a defence on its own: a screenshot bypasses it and some models ignore it. The docs say so.
- Nothing may reveal the right answer or the sources to the student (unchanged).

## The four parts

1. **Calculated questions.** Already generate datasets (`items`). Check the quiz uses Moodle's per-student dataset and that the format guide tells Claude to prefer calculated questions for graded quizzes when the topic is numeric.
2. **Random slots by topic.** A graded quiz can take a slot "one random question from the category of unit X" instead of a fixed question. Needs `question_set_reference` slots in the `.mbz` and `shufflequestions=1`. The audit warns when a pool has fewer approved questions than the slots drawing from it (a pool must be larger than the draw, a guideline of at least 3 times; builder's call).
3. **Time limit.** `timelimit` in seconds per quiz, from the course draft (`quiz_minutes`). Default when absent: computed from the slots (calculated and essay questions get more minutes than multichoice; exact figures are the builder's call and live in one table). The format guide tells Claude to propose it and to say it in the review.
4. **Hidden prompt.** Opt-in per graded quiz (`hide_ai_prompt = true`, my call: accessibility, a screen reader reads the text aloud). The text is appended to each question's statement in invisible HTML, in Spanish and English. The review shows whether it is on and warns that screen readers read it. First check on the local Moodle that the invisible style survives restore and display; if it does not, the part is dropped and reported.

## Approaches considered

- **A (chosen):** all four, settings in the course draft, defaults safe. Cheapest for the teacher.
- B: settings in the window. Rejected: forms are not planned.
- C: only parts 1 and 3, skip the hidden prompt. Rejected by the owner, who asked for all four.

## Left to the builder

Pool-size ratio, minute table, exact hidden wording, how the audit words its warnings (Spanish), tests per part (`should_x_when_y`, real `.mbz` read back, plus a restore check in local Moodle).

## Order of work

Part 3 (smallest), part 4 (with the Moodle check), part 2 (largest), part 1 (verification and guide text). One branch, one release at the end, on the owner's go-ahead.
