## Description

<!-- Provide a brief description of the changes in this PR -->

## Type of Change

<!-- Mark the relevant option with an "x" -->

- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] Performance improvement
- [ ] Code refactoring
- [ ] Tests

## Related Issues

<!-- Link to related issues using #issue_number -->

Fixes #
Relates to #

## Changes Made

<!-- List the main changes made in this PR -->

- Change 1
- Change 2
- Change 3

## Testing

<!-- Describe the tests you ran and how to reproduce them -->

### Test Configuration

- **OS**: [e.g., macOS 13.0]
- **Rust Version**: [e.g., 1.89.0]

### Test Cases

- [ ] All existing tests pass (`cargo test`)
- [ ] Added new tests for new functionality
- [ ] Manual testing performed

**Test commands run:**

```bash
cargo test
cargo clippy -- -D warnings
cargo fmt -- --check
```

## Performance Impact

<!-- If applicable, describe any performance implications -->

- [ ] No performance impact
- [ ] Performance improved
- [ ] Performance decreased (with justification)

**Benchmarks (if applicable):**

```
Before: ...
After:  ...
```

## Documentation

- [ ] Code is self-documenting
- [ ] Added/updated doc comments
- [ ] Updated README.md
- [ ] Updated CHANGELOG.md
- [ ] Added examples

## Checklist

<!-- Mark completed items with an "x" -->

- [ ] My code follows the project's code style
- [ ] I have performed a self-review of my code
- [ ] I have commented my code, particularly in hard-to-understand areas
- [ ] I have made corresponding changes to the documentation
- [ ] My changes generate no new warnings
- [ ] I have added tests that prove my fix is effective or that my feature works
- [ ] New and existing unit tests pass locally with my changes
- [ ] Any dependent changes have been merged and published

## Screenshots / Examples

<!-- If applicable, add screenshots or code examples showing the changes -->

```rust
// Example usage of new feature
```

## Additional Notes

<!-- Add any additional notes, concerns, or context for reviewers -->

## Reviewer Checklist

<!-- For maintainers -->

- [ ] Code quality is acceptable
- [ ] Tests are adequate
- [ ] Documentation is complete
- [ ] No breaking changes (or properly documented)
- [ ] Ready to merge
