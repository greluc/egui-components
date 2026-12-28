# Component reference

Identify the component, supported version, intended readers and the question this reference answers.

## Architecture

Name the owner of the data. Trace one request across the component boundary. Describe dependencies, storage and what happens if a dependency is unavailable.

## Interface contract

| Input | Constraint | Result |
| --- | --- | --- |
| Required value | Type and unit | Describe the normal output. |
| Optional value | Default | Show what happens if omitted. |
| Invalid value | Limit | Give the error and recovery action. |

## Verification

Specify a starting state, test input and expected output. Include one failure case and state how to return to a known state.

### Revision record

Record the revision, owner, date, scope and compatibility impact. Link to the test evidence and the decision that authorised the change.
