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
      "keyring": {
        "description": "The keyring the agent signs in from, by its tool template's\nid.",
        "type": "string",
        "minLength": 64,
        "maxLength": 64,
        "pattern": "^[0-9a-f]{64}$"
      },
      "max_wait_seconds": {
        "description": "The most seconds one call to the model may spend waiting, in\nall, where OpenRouter limits the account and says how long to\nwait. A wait that would go past it fails the run at once; `0`\nnever waits.",
        "type": "integer",
        "format": "uint64",
        "minimum": 0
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
    "additionalProperties": false,
    "required": [
      "model",
      "keyring",
      "max_wait_seconds"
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
        },
        "additionalProperties": false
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
        },
        "additionalProperties": false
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

### 1. Make its keyring

The agent signs in from a keyring: a tool of
[`openrouter-unofficial-keyring`](https://diverge.network/registry/ronald/openrouter-unofficial-keyring).
Make a tool template. This is version 1.0.6 of the keyring, released with
this agent:

```json
{
  "image": {"digest": "sha256:3bd6baf52892054259bb0813d1d94b9d332b20d52c55391b2906111588742dcb",
            "references": [{"registry": "registry.diverge.network", "name": "ronald/openrouter-unofficial-keyring"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {"openrouter_agent_digest": "sha256:<this image's digest>"},
  "authorizer": "none"
}
```

Attach it to the agent you will keep the API key through, such as a
Citizen. Then send that agent the key, and ask it to call
`openrouter-unofficial-keyring_set_openrouter_api_key` with it.

- **The keyring exists once an agent has it**, and an OpenRouter agent
  cannot run until it holds the key.
- **This is done once.** Any number of OpenRouter agents sign in from
  one keyring.
- **The key is then in that agent's messages and its log.**

### 2. Make the agent

Make an agent template, and an agent from it:

```json
{
  "type": "agent",
  "image": {"digest": "sha256:<this image's digest>",
            "references": [{"registry": "registry.diverge.network", "name": "ronald/openrouter-unofficial-agent"}]},
  "extra_memory": 0,
  "extra_disk": 0,
  "arguments": {"model": "<vendor/name>", "keyring": "<the keyring's template id>", "max_wait_seconds": 600},
  "authorizer": {"template": "<an authorizer tool's template id>"},
  "tools": []
}
```

| argument | what it is |
|---|---|
| `model` | The model to route to, as OpenRouter names it: `vendor/name`. Required. |
| `keyring` | The keyring it signs in from, by its tool template's id. Required. |
| `max_wait_seconds` | The most seconds one call to the model may spend waiting, in all, where OpenRouter limits the account and says how long to wait. A longer wait fails the run at once. `0` never waits. Required. |
| `system_prompt` | Text sent as the conversation's first message. |
| `reasoning` | How the model reasons, where it does. |
| `verbosity` | How detailed its answers are. |
| `provider` | Which of OpenRouter's providers the model may be routed to. |
| `context_compression` | What OpenRouter does when the conversation outgrows the model's context. |
| `temperature`, `top_p`, `top_k`, `top_a`, `min_p`, `frequency_penalty`, `presence_penalty`, `repetition_penalty`, `logit_bias`, `stop`, `max_tokens`, `max_completion_tokens`, `top_logprobs` | OpenRouter's own sampling parameters, each passed on as you give it. |

The other arguments are optional, and any other is refused. The schema
beside this page has each one's values.

- **`authorizer`** must let the agent use its keyring: see
  [What it is allowed to do](#what-it-is-allowed-to-do).
- **`tools`**: the tool templates the model is to have. More are
  attached to the agent later. It does not need the keyring there.

## Using it

Send it a chat message.

- **One agent is one conversation.** Each message continues it.
- **It takes text, images, audio and files.** It takes no structured
  decisions.
- **A message sent while the agent is working joins what it is
  doing.**

- **Where OpenRouter limits the account and says how long to wait**, the
  agent waits and asks again, up to `max_wait_seconds`. A notification
  of the `kind` `waiting` carries what OpenRouter said, and the
  `seconds` it waits. A limit that does not say how long fails the run.

## What it is allowed to do

What its template's `authorizer` allows. It makes one request, and
gives a justification with it:

| request | what for |
|---|---|
| `tools/api`, of the keyring it names | to get the API key at the start of every run, and to report how the run on it ended |

- **An authorizer tool** of yours has to allow `tools/api` on the
  keyring, and no more.
- **`"admin"`** allows it too. The model has only the tools you give the
  agent, and no way to make a request of its own, so the agent still
  makes no other.
- **`"none"`** keeps the agent from signing in, so it cannot run.

**To let the agent manage its API key**, give it the keyring as a tool:
attach it, or list it in `tools`. It can then set the key, and list the
runs made on it. It is never shown the key.

## What it keeps

The conversation, for as long as the agent exists.

A new release of this image needs a new keyring. A keyring serves the
agents of one digest of this image: make another for the new digest,
and set the key in it.

## If it does not run

| what you see | why | what to do |
|---|---|---|
| The run fails with "the agent is not authorized to use its keyring" | Its `authorizer` refused, and what it said follows | Have the authorizer allow `tools/api` on the keyring |
| The run fails with "the civilization has no keyring made from the template" | No agent has ever had the keyring `keyring` names | Attach the keyring to an agent, and set the key in it |
| The run fails with "an agent of another image than the one this keyring is for" | The keyring's `openrouter_agent_digest` is another image's | Make a keyring with this image's digest |
| The run fails with "the keyring holds no OpenRouter API key: set one in it" | No key was set in the keyring the agent names | Set the key in it |
| The run fails with what OpenRouter said | The key was refused, or the account is out of credits: the keyring's list of runs says which. Any other failure is OpenRouter's or the model's provider's | Set a working key, add credits, or try again |
| The same, with the `status` 429 | The account is limited, and OpenRouter did not say how long, or said the `seconds` shown, more than `max_wait_seconds` leaves | Try again later, or make an agent with a higher `max_wait_seconds` |
| The agent does not start, and the error names an argument | An argument is missing, or is one the agent does not take | Give the three required ones, and check the others' names |

Source: [github.com/WiggidyW/diverge-openrouter-unofficial](https://github.com/WiggidyW/diverge-openrouter-unofficial),
in the folder [`openrouter-unofficial-agent`](https://github.com/WiggidyW/diverge-openrouter-unofficial/tree/main/openrouter-unofficial-agent).
