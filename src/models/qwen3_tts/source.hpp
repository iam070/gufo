// The Qwen3-TTS variants the registry does not pin, resolved when they are
// installed: `gufo model install Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign`. Base
// is declared in the extension's metadata with files pinned by revision.
#ifndef GUFO_MODELS_QWEN3_TTS_SOURCE_HPP_
#define GUFO_MODELS_QWEN3_TTS_SOURCE_HPP_

#include <gufo/ext/json.hpp>
#include <gufo/ext/model_source.hpp>

#include <cctype>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace gufo::models::qwen3_tts::source {

inline constexpr std::string_view kOwner = "Qwen";

// The 12Hz 1.7B checkpoints this runtime serves beyond registry-pinned Base;
// the 0.6B, 25Hz and GGUF checkpoints are not supported.
inline const std::vector<std::string> kVariants = {
    "Qwen3-TTS-12Hz-1.7B-CustomVoice", "Qwen3-TTS-12Hz-1.7B-VoiceDesign"};

// Repository files the runtime does not read: the card and the git metadata.
inline const std::vector<std::string> kExclude = {"README.md",
                                                  ".gitattributes"};

// The model ID: the repository name, lowercased
// ("qwen3-tts-12hz-1.7b-voicedesign").
inline std::string ModelId(std::string_view repo) {
  std::string id;
  for (const char c : repo.substr(repo.find('/') + 1)) {
    const auto lower =
        static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    const bool keep = std::isalnum(static_cast<unsigned char>(lower)) ||
                      lower == '.' || lower == '_' || lower == '-';
    id += keep ? lower : '-';
  }
  while (!id.empty() &&
         !std::isalnum(static_cast<unsigned char>(id.front()))) {
    id.erase(id.begin());
  }
  return id;
}

// Resolves `Qwen/Qwen3-TTS-12Hz-1.7B-<Variant>`: the default branch revision,
// every file but the card, one --model component over the whole directory.
inline ext::ModelSourceModel Resolve(std::string_view repo,
                                     const ext::ModelSourceHub& hub) {
  const std::string name(repo.substr(repo.find('/') + 1));
  bool known = false;
  for (const auto& variant : kVariants) {
    known = known || name == variant;
  }
  if (!known) {
    if (name == "Qwen3-TTS-12Hz-1.7B-Base") {
      throw std::runtime_error(
          "the registry pins Base: gufo model install qwen3-tts");
    }
    throw std::runtime_error("not a Qwen3-TTS 12Hz 1.7B variant: " + name);
  }
  const auto info = json::parse(hub.api("models/" + std::string(repo)));
  const std::string revision = info.member_str("sha");
  if (revision.size() != 40) {
    throw std::runtime_error(
        "cannot read the default branch revision of " + std::string(repo));
  }
  ext::ModelSourceComponent weights;
  weights.role = "weights";
  weights.option = "--model";
  weights.repo = repo;
  weights.revision = revision;
  weights.entry = ".";
  weights.exclude = kExclude;
  ext::ModelSourceModel model;
  model.id = ModelId(repo);
  // The family license the registry pins Base with; the cards agree.
  model.license = "apache-2.0";
  model.description =
      std::string(repo) + ", BF16 safetensors with speech tokenizer";
  model.components.push_back(std::move(weights));
  return model;
}

}  // namespace gufo::models::qwen3_tts::source

#endif  // GUFO_MODELS_QWEN3_TTS_SOURCE_HPP_