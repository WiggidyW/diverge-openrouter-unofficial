# diverge-openrouter-unofficial

An unofficial [Diverge](https://github.com/divergenetwork/Diverge) agent
for [OpenRouter](https://openrouter.ai): a chat-completions loop against
a model of your choosing, with your own API key, whose tools are the
tools Diverge serves the agent.

This project is not made, endorsed or supported by OpenRouter. You need
your own OpenRouter account and API key, and its terms apply to you.

Two images, each with a page of its own that says how to set it up and
use it:

| image | what it is |
|---|---|
| [`openrouter-unofficial-agent`](openrouter-unofficial-agent/.diverge/DIVERGE.md) | The agent. You give it a model, and any of OpenRouter's sampling, reasoning and routing parameters. It takes chat, with text, images, audio and files. |
| [`openrouter-unofficial-keyring`](openrouter-unofficial-keyring/.diverge/DIVERGE.md) | The agent's keyring: the tool that holds the OpenRouter API key. Every agent of the image shares one. |

What to know first:

- **The API key is no argument.** You set it in the keyring once, and
  every agent of the image signs in from it.
- **Every run is charged to your OpenRouter account.**

## Images

What follows is for building and releasing the images. Using them
takes nothing below this line but the table of digests.

| image | where | version | digest |
|---|---|---|---|
| the keyring | [`registry.diverge.network/ronald/openrouter-unofficial-keyring`](https://diverge.network/registry/ronald/openrouter-unofficial-keyring) | 1.0.5 | `sha256:07c6886e619e62ae91ce773c722a98dfbe8bf87466438516434999093cdbc51a` |
| the keyring | the same | 1.0.4 | `sha256:d5e4b920c539cd9bc83a01be47cdb997ef0465bfd42e5df9227eef23d35a8fbd` |
| the keyring | the same | 1.0.2 | `sha256:8feafbb8014b28b92c5b0f870e80bf3631ee4313a6e4eb701f9b569f23752fa3` |
| the keyring | the same | 1.0.1 | `sha256:bfd74afb859a81a24c96ded6640124b2f11fdc2a09ea40f7d1a75fdd5c6df4c4` |
| the keyring | the same | 1.0.0 | `sha256:52b7f67c48ebab0fc2915caa22a188caff669cafd28d1ab7c7e63124097e74c6` |
| the agent | [`registry.diverge.network/ronald/openrouter-unofficial-agent`](https://diverge.network/registry/ronald/openrouter-unofficial-agent) | 1.0.6 | `sha256:8887fef42ccff3c71396583c57da8893e8c78481318cf2bcab28ed470ee32fd7` |
| the agent | the same | 1.0.5 | `sha256:a63599f224c3508a4ad9726d8c8e4505ac24c0b1355740fb3a2c635f9ea53b18` |
| the agent | the same | 1.0.3 | `sha256:b3d96927e3bc2069156ef23d0b76b3d1d2700dc1d6d9aac8edac457594932970` |
| the agent | the same | 1.0.2 | `sha256:5d9c82d83b11746cdbd2402306ebf29a443768e0a87f61b5f008b28f61ec1932` |
| the agent | the same | 1.0.1 | `sha256:d391cdb47eefeeec732fbea2dea3c52c02595e76e9d096246120ee7a29d78fae` |
| the agent | the same | 1.0.0 | `sha256:808ec3c945c0f2e5740311931755f6f4f22647135a5bfc37c91c46c14486bda4` |

The agent's 1.0.0 is from before the keyring: it declares none, and
takes its key as the argument `api_key`. Each image is built for
`linux/amd64` and `linux/arm64`. Each image's document states its
arguments in full, with their schema:

- [The agent's](openrouter-unofficial-agent/.diverge/DIVERGE.md)
- [The keyring's](openrouter-unofficial-keyring/.diverge/DIVERGE.md)

## Building

The repository is one workspace, and each image is built from its
root. The crates take the Diverge SDK from crates.io, so a build needs
the network and nothing beside the repository:

```sh
podman build -f openrouter-unofficial-keyring/Containerfile .
podman build -f openrouter-unofficial-agent/Containerfile .
```

## Releasing

Each image has a workflow, run by hand: on GitHub, **Actions**, then
**release keyring** or **release agent**, then **Run workflow**.

- **The version** is the `version` in the image's own `Cargo.toml`.
- **The keyring first, then the agent.** The agent names its keyring
  by digest: release the keyring, read its digest from the run's
  summary, set `KEYRING_DIGEST` in
  `openrouter-unofficial-agent/src/keyring.rs`, commit, and release
  the agent. Then put the same digest in the
  keyring template the agent's own `DIVERGE.md` shows.
- **It signs in with no secret:** each registry repository lists this
  GitHub repository as a publisher.
- **The version of Diverge it is built for** is the version of the
  `diverge-sdk` dependency in the root's `[workspace.dependencies]`.
  The registry is told it of the image just published. The dependency
  must name one version, as `"1.0.4"` or `{ version = "1.0.4" }` do.

## License

MIT. See [LICENSE](LICENSE).
