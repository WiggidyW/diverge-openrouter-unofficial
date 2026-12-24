---
{
  "type": "agent",
  "name": "openrouter-unofficial-agent",
  "description": "An unofficial agent that runs a chat-completions loop against OpenRouter, with the API key in its keyring.",
  "schema": {
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "Agent",
    "description": "What the agent runs: the model, and what OpenRouter is told about\nsampling, reasoning and routing. No credential is an argument.",
    "type": "object",
    "properties": {
      "model": {
        "description": "The model to route to, in OpenRouter's `vendor/name` form.",
        "type": "string"
      },
      "keyring_manager": {
        "description": "Whether the agent itself may change the credential it signs in\nwith: set the API key, and list the runs made on it. With\n`false` it signs in from its keyring and cannot change what is\nin it.",
        "type": "boolean"
      },
      "system_prompt": {
        "description": "The system prompt's text, sent as the conversation's leading\nmessage.",
        "type": [
          "string",
          "null"
        ]
      },
      "top_logprobs": {
        "description": "How many alternatives to report per token. Absent means report\nno log probabilities at all.",
        "type": [
          "integer",
          "null"
        ],
        "format": "uint64",
        "minimum": 0
      },
      "frequency_penalty": {
        "description": "Penalise tokens by how often they have appeared.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "logit_bias": {
        "description": "Per-token additive bias on the logits, keyed by token id.",
        "type": [
          "object",
          "null"
        ],
        "additionalProperties": {
          "type": "integer",
          "format": "int64"
        }
      },
      "max_completion_tokens": {
        "description": "Cap on generated tokens, counting reasoning tokens.",
        "type": [
          "integer",
          "null"
        ],
        "format": "uint64",
        "minimum": 0
      },
      "presence_penalty": {
        "description": "Penalise tokens for having appeared at all, regardless of count.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "stop": {
        "description": "Sequences that end generation.",
        "anyOf": [
          {
            "$ref": "#/$defs/Stop"
          },
          {
            "type": "null"
          }
        ]
      },
      "temperature": {
        "description": "Sampling temperature.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "top_p": {
        "description": "Nucleus sampling threshold.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "max_tokens": {
        "description": "Cap on generated tokens, excluding reasoning tokens.",
        "type": [
          "integer",
          "null"
        ],
        "format": "uint64",
        "minimum": 0
      },
      "min_p": {
        "description": "Minimum probability, relative to the most likely token, for a\ntoken to be considered.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "provider": {
        "description": "Which backing providers to route to.",
        "anyOf": [
          {
            "$ref": "#/$defs/Provider"
          },
          {
            "type": "null"
          }
        ]
      },
      "reasoning": {
        "description": "Reasoning configuration.",
        "anyOf": [
          {
            "$ref": "#/$defs/Reasoning"
          },
          {
            "type": "null"
          }
        ]
      },
      "repetition_penalty": {
        "description": "Multiplicative penalty on tokens already produced.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "top_a": {
        "description": "Sample only from tokens above a threshold scaled by the most\nlikely token's probability.",
        "type": [
          "number",
          "null"
        ],
        "format": "double"
      },
      "top_k": {
        "description": "Sample only from the k most likely tokens.",
        "type": [
          "integer",
          "null"
        ],
        "format": "uint64",
        "minimum": 0
      },
      "verbosity": {
        "description": "How detailed responses should be.",
        "anyOf": [
          {
            "$ref": "#/$defs/Verbosity"
          },
          {
            "type": "null"
          }
        ]
      },
      "context_compression": {
        "description": "What to do when the request exceeds the context window.",
        "anyOf": [
          {
            "$ref": "#/$defs/ContextCompression"
          },
          {
            "type": "null"
          }
        ]
      }
    },
    "required": [
      "model",
      "keyring_manager"
    ],
    "$defs": {
      "Stop": {
        "description": "Sequences that end generation when produced.\n\nUntagged: one sequence goes on the wire as a bare string and\nseveral as an array, matching what providers accept without a\ncaller having to wrap a single sequence in a list.",
        "anyOf": [
          {
            "description": "One sequence.",
            "type": "string"
          },
          {
            "description": "Several. Providers typically cap this around four.",
            "type": "array",
            "items": {
              "type": "string"
            }
          }
        ]
      },
      "Provider": {
        "description": "Which backing providers OpenRouter may route to, and in what order.\n\nOpenRouter fronts many providers for one model, and they differ in\nprice, throughput and quantization — so \"which model\" does not\nfully determine what answers.",
        "type": "object",
        "properties": {
          "allow_fallbacks": {
            "description": "Whether to fall back to a provider outside the preferences when\nnone of them can serve the request.",
            "type": [
              "boolean",
              "null"
            ]
          },
          "require_parameters": {
            "description": "Only route to providers supporting every parameter sent.\nWithout this, unsupported parameters are silently dropped.",
            "type": [
              "boolean",
              "null"
            ]
          },
          "order": {
            "description": "Preferred providers, most preferred first.",
            "type": [
              "array",
              "null"
            ],
            "items": {
              "type": "string"
            }
          },
          "only": {
            "description": "Route to these and no others.",
            "type": [
              "array",
              "null"
            ],
            "items": {
              "type": "string"
            }
          },
          "ignore": {
            "description": "Never route to these.",
            "type": [
              "array",
              "null"
            ],
            "items": {
              "type": "string"
            }
          },
          "quantizations": {
            "description": "Acceptable weight quantizations. A more aggressively quantized\nmodel is cheaper and measurably different.",
            "type": [
              "array",
              "null"
            ],
            "items": {
              "$ref": "#/$defs/ProviderQuantization"
            }
          }
        }
      },
      "ProviderQuantization": {
        "description": "A weight quantization level.",
        "oneOf": [
          {
            "description": "4-bit integer.",
            "type": "string",
            "const": "int4"
          },
          {
            "description": "8-bit integer.",
            "type": "string",
            "const": "int8"
          },
          {
            "description": "4-bit float.",
            "type": "string",
            "const": "fp4"
          },
          {
            "description": "6-bit float.",
            "type": "string",
            "const": "fp6"
          },
          {
            "description": "8-bit float.",
            "type": "string",
            "const": "fp8"
          },
          {
            "description": "16-bit float (half).",
            "type": "string",
            "const": "fp16"
          },
          {
            "description": "16-bit brain float.",
            "type": "string",
            "const": "bf16"
          },
          {
            "description": "32-bit float (full).",
            "type": "string",
            "const": "fp32"
          },
          {
            "description": "Not reported.",
            "type": "string",
            "const": "unknown"
          }
        ]
      },
      "Reasoning": {
        "description": "How much the model should reason before answering, and how much of\nthat reasoning to report.",
        "type": "object",
        "properties": {
          "enabled": {
            "description": "Whether to reason at all.",
            "type": [
              "boolean",
              "null"
            ]
          },
          "max_tokens": {
            "description": "A token budget for reasoning. Mutually exclusive with\n[`effort`](Self::effort) on most models — a budget and a level\nare two ways of saying the same thing.",
            "type": [
              "integer",
              "null"
            ],
            "format": "uint64",
            "minimum": 0
          },
          "effort": {
            "description": "How hard to reason, as a level rather than a budget.",
            "anyOf": [
              {
                "$ref": "#/$defs/ReasoningEffort"
              },
              {
                "type": "null"
              }
            ]
          },
          "summary_verbosity": {
            "description": "How much of the reasoning to summarise back.",
            "anyOf": [
              {
                "$ref": "#/$defs/ReasoningSummaryVerbosity"
              },
              {
                "type": "null"
              }
            ]
          }
        }
      },
      "ReasoningEffort": {
        "description": "How hard the model should reason.",
        "oneOf": [
          {
            "type": "string",
            "enum": [
              "minimal",
              "low",
              "medium",
              "high",
              "xhigh"
            ]
          },
          {
            "description": "Do not reason.",
            "type": "string",
            "const": "none"
          }
        ]
      },
      "ReasoningSummaryVerbosity": {
        "description": "How much of the reasoning to summarise in the response.",
        "oneOf": [
          {
            "description": "Let the model decide.",
            "type": "string",
            "const": "auto"
          },
          {
            "description": "Brief.",
            "type": "string",
            "const": "concise"
          },
          {
            "description": "Thorough.",
            "type": "string",
            "const": "detailed"
          }
        ]
      },
      "Verbosity": {
        "description": "How detailed the model's responses should be. A hint — not every\nmodel honours it.",
        "oneOf": [
          {
            "description": "Concise.",
            "type": "string",
            "const": "low"
          },
          {
            "description": "Balanced.",
            "type": "string",
            "const": "medium"
          },
          {
            "description": "Thorough.",
            "type": "string",
            "const": "high"
          },
          {
            "description": "As detailed as the model will go.",
            "type": "string",
            "const": "max"
          }
        ]
      },
      "ContextCompression": {
        "description": "Which compression engine to enable when a request would otherwise\nexceed the model's context window. Maps onto OpenRouter's\nrequest-body `plugins` array.",
        "oneOf": [
          {
            "description": "Drops content from the middle of the conversation. The only\nengine documented today.",
            "type": "string",
            "const": "middle_out"
          }
        ]
      }
    }
  },
  "memory": 134217728,
  "disk": 1073741824,
  "mode": "lazy",
  "chat": {
    "prompt_modalities": {
      "image": true,
      "audio": true,
      "file": true
    }
  },
  "structured_decisions": false
}
---
# OpenRouter agent (unofficial)

An agent whose replies come from a model on **OpenRouter**, reached
with **your own API key**, with the tools Diverge serves the agent.

This image is not made, endorsed or supported by OpenRouter. Its terms
apply to you.

## Before you start

An OpenRouter account and its API key. Every run is charged to that
account.

## Setting it up

### 1. Make the agent

```bash
diverge run agents templates create '{
  "image": {"digest": "sha256:<this image's digest>",
            "references": [{"registry": "registry.diverge.network", "name": "ronald/openrouter-unofficial-agent"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {"model": "<vendor/name>", "keyring_manager": false}
}'
# {"created":"<agent template id>"}
diverge run agents create '{"template":"<agent template id>","name":"<name>"}'
```

| argument | what it is |
|---|---|
| `model` | The model to route to, as OpenRouter names it: `vendor/name`. Required. |
| `keyring_manager` | `true` or `false`: whether the agent itself may change the API key it signs in with. Required. |
| `system_prompt` | Text sent as the conversation's first message. |
| `reasoning` | How the model reasons, where it does. |
| `verbosity` | How detailed its answers are. |
| `provider` | Which of OpenRouter's providers the model may be routed to. |
| `context_compression` | What OpenRouter does when the conversation outgrows the model's context. |
| `temperature`, `top_p`, `top_k`, `top_a`, `min_p`, `frequency_penalty`, `presence_penalty`, `repetition_penalty`, `logit_bias`, `stop`, `max_tokens`, `max_completion_tokens`, `top_logprobs` | OpenRouter's own sampling parameters, each passed on as you give it. |

Everything but the first two is optional. The schema beside this page
has each one's values.

### 2. Put your API key in its keyring

Every agent made from this image signs in from one shared keyring, a
tool of its own image. An agent cannot run until the keyring holds the
key, so make the keyring and set the key before the first message.

The keyring is filled through an agent that may use its tools: give it
to one, such as a Citizen. An OpenRouter agent may use them only where
its template says `"keyring_manager": true`. Make the keyring, and give
it to that agent:

```bash
diverge run tools templates create '{
  "image": {"digest": "sha256:d5e4b920c539cd9bc83a01be47cdb997ef0465bfd42e5df9227eef23d35a8fbd",
            "references": [{"registry": "registry.diverge.network", "name": "ronald/openrouter-unofficial-keyring"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {"openrouter_agent_digest": "sha256:<this image's digest>"}
}'
# {"created":"<keyring template id>"}
diverge run agents edit '{"agent":{"name":"<that agent>"},"patch":[{"op":"add","path":"/tools/<keyring template id>","value":{}}]}'
```

Then have that agent put in the API key: send it the credential and ask
it to call `openrouter-unofficial-keyring_set_openrouter_api_key` with
it.

```bash
diverge run agents message '{"agent":{"name":"<that agent>"},"type":"chat","watch":true,
  "content":[{"type":"text","text":"Call openrouter-unofficial-keyring_set_openrouter_api_key with openrouter_api_key set to <the credential>."}]}'
```

- **Copy the keyring's template as it is**, with the same digest of
  this image you gave the agent. The agent finds its keyring by that
  template: one that differs is another keyring, which no agent signs
  in from.
- **This is done once.** Every later agent of this image shares the
  same keyring, and needs no step 2.
- **The credential is then in that agent's messages and its log**, and
  in your shell's history.

### 3. Give it more tools

The agent is served every tool its record lists. Add one with the
tool's template id:

```bash
diverge run agents edit '{"agent":{"name":"<name>"},"patch":[{"op":"add","path":"/tools/<tool template id>","value":{}}]}'
```

## Using it

```bash
diverge run agents message '{"agent":{"name":"<name>"},"type":"chat","watch":true,
  "content":[{"type":"text","text":"hello"}]}'
```

- **One agent is one conversation.** Each message continues it.
- **It takes text, images, audio and files.** It takes no structured
  decisions.
- **A message sent while the agent is working joins what it is
  doing.**

## What it is allowed to do

It asks to use the API of the tools it has, which is how it signs in
from its keyring. It asks the civilization for nothing else.

With `keyring_manager: true` the agent can also set the API key, and
list the runs made on it. It is never shown the key.

## What it keeps

The conversation, for as long as the agent exists.

A new release of this image is a new keyring. Agents made from another
digest of this image do not share this one's key: do step 2 again for
them.

## If it does not run

| what you see | why | what to do |
|---|---|---|
| The run fails with "the keyring holds no OpenRouter API key: set one in it" | No key was set, or it was set in a keyring made from another template | Step 2 again, exactly as written. `diverge run agents get '{"agent":{"name":"<name>"}}'` shows, under `dependencies`, the id of the keyring template you made, when it is right |
| The run fails with what OpenRouter said | The key was refused, or the account is out of credits. The keyring's list of runs says which | Set a working key, or add credits |

Source: [github.com/WiggidyW/diverge-openrouter-unofficial](https://github.com/WiggidyW/diverge-openrouter-unofficial),
in the folder [`openrouter-unofficial-agent`](https://github.com/WiggidyW/diverge-openrouter-unofficial/tree/main/openrouter-unofficial-agent).
