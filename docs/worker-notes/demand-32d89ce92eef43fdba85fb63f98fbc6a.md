Read the repository plan and rules before edits.
Fix the reported unused test class and refurb finding with small changes.
Use focused checks for the affected Python binding and tests.
Do not run the whole project gate in this attempt.
Reproduced both reported findings. Referenced the test class in unittest.main and used starmap for ratio arguments. Focused Python tests and lint checks are running.
