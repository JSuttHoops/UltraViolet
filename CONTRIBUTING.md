# Contributing to UltraViolet

Keep each pull request focused on one change. Coding agents are welcome. Review the diff and try the result yourself. If you used an agent, please consider listing the model and version in your pull request. It’s optional and helps others trace how the change was made.

## Report a camera problem

Include your VioletOS and UltraViolet versions, handset model or emulator, camera, capture mode and steps to reproduce the problem. For image quality issues, compare a **Both** pair from the same shutter press. A description is fine. Only share photos you have permission to publish, and remove location data, faces and other private details first.

If you can reproduce a camera or driver issue in the system camera, consider contributing the smallest example or fix to [VioletOS](https://github.com/Immortal-Protocols/VioletOS). That helps other camera apps too.

## Test your change

Test every function you add or change, including failure cases. Add a regression test for each fix. From a [prepared checkout](docs/testing.md#standalone-checkout), run the following checks.

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python -m unittest discover -s tools -v
```

For capture and editing changes, try all three modes and check that **Save copy** leaves the original intact. Reopen a custom film after restarting. For UI changes, check reduced motion and include a screenshot or short recording with a sample image.

In your pull request, describe what changed, where you tested it and anything you couldn’t verify. Say whether you used a handset or the emulator.

## Write for a new contributor

Update the README when setup or behavior changes. Use plain language and check the steps from a fresh checkout. If the architecture changes, a small Mermaid diagram showing how the parts connect is encouraged.
