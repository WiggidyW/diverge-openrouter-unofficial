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
  "keyring_manager": false
}
```

| argument | what it is |
|---|---|
| `model` | The model to route to, in OpenRouter's `vendor/name` form. Required. |
| `keyring_manager` | Whether the agent itself may change the credential in its keyring. Required. |
| `system_prompt` | The text sent as the conversation's leading message. Optional. |
| `dependencies` | More tool containers the agent depends on, beside its keyring. Optional. |
| the rest | Sampling and routing parameters OpenRouter takes, passed through as given. All optional. |

No credential is an argument. The OpenRouter API key is in the agent's
keyring: see "The keyring".

## How it works

- **One agent, one conversation.** The conversation is kept in the
  agent's compartment of the scope `instance`. A run resumes it, and
  it is saved at every point it is whole.
- **A simple loop.** Each turn sends the conversation to OpenRouter and
  streams what comes back. Where the model calls tools, the agent calls
  them through Diverge and goes again with their answers.
- **A message during a run joins the run.** It is attached beside the
  next tool response where the model has called a tool, and is the next
  turn where it has not.
- **Chat only.** It takes text, images, audio and files, and no
  structured decisions.

## The two images

- **`openrouter-unofficial-agent`** is the agent: the chat-completions
  loop. It declares the keyring as its dependency by itself.
- **`openrouter-unofficial-keyring`** is the agent's keyring: a
  dependency tool that holds one OpenRouter API key, in its
  compartment of the scope `template`.

### The keyring

- **One for every agent of the agent's image.** The keyring is of
  scope `template`, and the agent declares it with one argument, the
  digest of the agent's own image. Every agent of that image declares
  the same keyring, whatever its own template.
- **Two tools:** `set_openrouter_api_key`, and
  `list_openrouter_api_key_runs`, newest first, by `limit` and an
  optional `before_index`. Neither returns the key.
- **A run has an index, a time, and a status:** `success`,
  `authorization_failure` or `usage_limited`, a failure also saying
  whether it was `partial` or up front. A key's runs go with it for
  good: setting the API key deletes the runs of the key it replaces.
- **Who is served the tools.** Every request carries the caller the
  daemon attested. An agent whose image is the OpenRouter agent's is
  served them only where its template's `keyring_manager` is `true`,
  which the keyring reads from the daemon. Every other caller is
  served them.
- **Its API is how the agent signs in.** Two requests beneath `/api`,
  which the agent makes through the daemon, and which only an agent
  of the keyring's image is answered. `keyring_manager` plays no part
  in them.

  | request | body | answer |
  |---|---|---|
  | `POST /api/credentials` | `{"model"}` | `{"credentials": [{"kind", "id", "credential"}]}`: the key, or none |
  | `POST /api/reports` | `{"kind", "id", "model", "status", "partial"}` | `204`; `404` where the key is gone |

- **What each side declares.** The keyring's image document states
  `"api": true`. The agent asks the daemon for `api` over the
  dependency tools attached to it. The keyring asks for `get` and
  `arguments` over the templates of the agents attached to it, to read
  `keyring_manager`.

### How a run signs in, and reports

- **A run asks the keyring for the key at its start.** With none set,
  the run is refused, saying so.
- **When the run is over, it tells the keyring what became of it,**
  once, as the last thing it does: `success`, or, where OpenRouter
  refused the key (`401`) or the account was out of credits (`402`),
  that. A failure for any other reason is not the key's, and is not
  told. Whether the report got through changes nothing.

## Images

| image | where | version | digest |
|---|---|---|---|
| the keyring | [`registry.diverge.network/ronald/openrouter-unofficial-keyring`](https://diverge.network/registry/ronald/openrouter-unofficial-keyring) | 1.0.1 | `sha256:bfd74afb859a81a24c96ded6640124b2f11fdc2a09ea40f7d1a75fdd5c6df4c4` |
| the keyring | the same | 1.0.0 | `sha256:52b7f67c48ebab0fc2915caa22a188caff669cafd28d1ab7c7e63124097e74c6` |
| the agent | [`registry.diverge.network/ronald/openrouter-unofficial-agent`](https://diverge.network/registry/ronald/openrouter-unofficial-agent) | 1.0.2 | `sha256:5d9c82d83b11746cdbd2402306ebf29a443768e0a87f61b5f008b28f61ec1932` |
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
  the agent. Until that is set, the agent declares an image no
  registry holds.
- **It signs in with no secret:** each registry repository lists this
  GitHub repository as a publisher.
- **The version of Diverge it is built for** is the version of the
  `diverge-sdk` dependency in the root's `[workspace.dependencies]`.
  The registry is told it of the image just published. The dependency
  must name one version, as `"1.0.2"` or `{ version = "1.0.2" }` do.

## License

MIT. See [LICENSE](LICENSE).
