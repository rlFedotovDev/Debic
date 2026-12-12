# Contributing to Debic

First of all, thank you for your interest in contributing to Debic!

Debic is an open-source compatibility layer designed to make it possible to install and run Debian `.deb` packages on Linux distributions that do not natively support them.

We welcome contributions of all kinds, including bug reports, code improvements, documentation, testing, and new ideas.

## Before You Start

Please keep the following things in mind:

- Debic is an independent project and is not officially affiliated with the Debian Project.
- The project is currently maintained primarily by one developer.
- Development takes place alongside school and other personal responsibilities.
- I have school, so I cannot dedicate all my time to Debic. Responses to issues, pull requests, and questions may take some time.
- Please be patient. A delayed response does not mean your contribution has been ignored.

Contributions are appreciated, but please don't expect instant reviews or releases.

## How to Contribute

### 1. Reporting Bugs

If you find a bug:

1. Check whether the issue has already been reported.
2. Open a new GitHub Issue.
3. Provide a clear description of the problem.
4. Include steps to reproduce it.
5. Include relevant logs, error messages, and system information.

Please avoid submitting vague bug reports.

### 2. Suggesting Features

Feature suggestions are welcome!

When proposing a feature, explain:

- What the feature should do.
- Why it would be useful.
- How it could fit into Debic.
- Whether it might introduce compatibility or security concerns.

### 3. Submitting Pull Requests

Before submitting a pull request:

1. Fork the repository.
2. Create a separate branch for your changes.
3. Make your changes.
4. Test your implementation.
5. Update documentation if necessary.
6. Submit a pull request describing your changes.

Keep pull requests focused on a single feature or bug fix whenever possible.

Large changes should be discussed in an Issue before implementation.

## Code Guidelines

Please follow these general guidelines:

- Write readable and maintainable code.
- Use meaningful variable and function names.
- Avoid unnecessary dependencies.
- Handle errors properly.
- Document complicated or non-obvious code.
- Avoid introducing breaking changes without discussion.
- Keep security and system stability in mind.

Debic interacts with the host operating system, so code that installs, removes, or modifies system files must be particularly carefully reviewed.

## Security

Security is especially important for a package compatibility tool.

Please:

- Never execute untrusted package scripts without appropriate safeguards.
- Validate package metadata and archive contents.
- Avoid unsafe filesystem operations.
- Never expose users to unnecessary privilege escalation.
- Report security vulnerabilities privately rather than publishing exploitable details in public Issues.

## Communication

Please be respectful and constructive when communicating with maintainers and other contributors.

Everyone has different experience levels, and beginners are welcome!

Remember that Debic is developed alongside school and other responsibilities. Please allow maintainers reasonable time to respond.

## License

By contributing to Debic, you agree that your contributions will be distributed under the project's existing license.

Please check the repository's `LICENSE` file before submitting your contribution.

## Thank You!

Every contribution matters, whether it is a single typo fix, a documentation improvement, a bug report, or a major feature.

Thank you for helping make Debic better!
