# diverge-openrouter-unofficial

An unofficial [Diverge](https://github.com/divergenetwork/Diverge) agent
for [OpenRouter](https://openrouter.ai): a chat-completions loop against
a model of your choosing, with your own API key, whose tools are the
tools Diverge serves the agent.

This project is not made, endorsed or supported by OpenRouter. You need
your own OpenRouter account and API key, and its terms apply to you.

It began as a copy of the `openrouter` agent in the Diverge repository.

## Making one

The agent's template arguments:

```json
{
  "model": "vendor/name",
  "api_key": "your OpenRouter API key"
}
```

| argument | what it is |
|---|---|
| `model` | The model to route to, in OpenRouter's `vendor/name` form. Required. |
| `api_key` | Your OpenRouter API key, the bearer token of every completion. Required, and not empty. |
| `system_prompt` | The text sent as the conversation's leading message. Optional. |
| `dependencies` | The tool containers the agent depends on. Optional. |
| the rest | Sampling and routing parameters OpenRouter takes, passed through as given. All optional. |

The key is an argument of the template, so whoever may read the
template's arguments may read the key.

## How it works

- **One agent, one conversation.** The conversation is kept in the
  agent's `instance` database. A run resumes it, and it is saved at
  every point it is whole.
- **A simple loop.** Each turn sends the conversation to OpenRouter and
  streams what comes back. Where the model calls tools, the agent calls
  them through Diverge and goes again with their answers.
- **A message during a run joins the run.** It is attached beside the
  next tool response where the model has called a tool, and is the next
  turn where it has not.
- **Chat only.** It takes text, images, audio and files, and no
  structured decisions.

## Image

`registry.diverge.network/ronald/openrouter-unofficial-agent`, for
`linux/amd64` and `linux/arm64`.

| version | digest |
|---|---|
| 1.0.0 | `sha256:808ec3c945c0f2e5740311931755f6f4f22647135a5bfc37c91c46c14486bda4` |

[The image's document](.diverge/DIVERGE.md) states its arguments in
full, with their schema.

## Building

The crate takes the Diverge SDK from crates.io, so a build
needs the network and nothing beside this directory:

```sh
podman build -f Containerfile .
```

## Releasing

Change `version` in `Cargo.toml`, commit, and run the `release`
workflow by hand: Actions, release, Run workflow. It builds both
platforms on their own runners, pushes them, and tags the pair with the
version and `latest`. It signs in with no secret: the registry
repository lists this GitHub repository as a publisher.

The release also tells the registry which version of Diverge the image
is built for: the version of the `diverge-sdk` dependency in
`Cargo.toml`. The dependency must name one version, as `"1.0.2"` or
`{ version = "1.0.2" }` do: a range, or a `git` or `path` dependency
with no version, stops the run before the build.

## License

MIT. See [LICENSE](LICENSE).
