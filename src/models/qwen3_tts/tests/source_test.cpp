// Tests for source.hpp: the Qwen3-TTS variant repositories resolved to
// models. No GPU, no network: the hub is a stub.
#include <gufo/ext/model_source.hpp>

#include <iostream>
#include <stdexcept>
#include <string>

#include "../source.hpp"

namespace {

int failures = 0;
#define CHECK(cond, what)                                       \
  do {                                                          \
    if (!(cond)) {                                              \
      std::cerr << "FAIL " << __LINE__ << ": " << what << "\n"; \
      ++failures;                                               \
    }                                                           \
  } while (0)

// A 40-hex stand-in for the default branch commit.
constexpr const char* kRevision = "0123456789abcdef0123456789abcdef01234567";

const std::string kInfo =
    std::string(R"({"id":"Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign",)") +
    "\"sha\":\"" + kRevision + "\"}";

ext::ModelSourceHub FakeHub(std::string* asked) {
  return ext::ModelSourceHub{
      .api = [asked](std::string_view path) {
        *asked = std::string(path);
        return kInfo;
      },
      .file = [](std::string_view, std::string_view, std::string_view) {
        return std::string();
      },
  };
}

void TestResolve() {
  std::string asked;
  const auto hub = FakeHub(&asked);
  const auto model = gufo::models::qwen3_tts::source::Resolve(
      "Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign", hub);
  CHECK(model.id == "qwen3-tts-12hz-1.7b-voicedesign",
        "the lowercased repository name");
  CHECK(asked == "models/Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign",
        "the hub info path");
  CHECK(model.components.size() == 1, "one component");
  CHECK(model.components[0].role == "weights", "weights role");
  CHECK(model.components[0].option == "--model", "served from --model");
  CHECK(model.components[0].repo == "Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign",
        "the repository");
  CHECK(model.components[0].revision == kRevision, "the default branch");
  CHECK(model.components[0].entry == ".", "the whole directory");
  CHECK(model.components[0].include.empty(), "no include list");
  CHECK(model.components[0].exclude.size() == 2, "card and git metadata out");
  CHECK(model.license == "apache-2.0", "the family license");
}

void TestModelId() {
  using gufo::models::qwen3_tts::source::ModelId;
  CHECK(ModelId("Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice") ==
            "qwen3-tts-12hz-1.7b-customvoice",
        "CustomVoice lowercases");
}

void TestRejects() {
  std::string asked;
  const auto hub = FakeHub(&asked);
  bool threw = false;
  try {
    gufo::models::qwen3_tts::source::Resolve("Qwen/Qwen3-TTS-0.6B-Base", hub);
  } catch (const std::runtime_error&) {
    threw = true;
  }
  CHECK(threw, "an unsupported checkpoint is rejected");
  threw = false;
  try {
    gufo::models::qwen3_tts::source::Resolve(
        "Qwen/Qwen3-TTS-12Hz-1.7B-Base", hub);
  } catch (const std::runtime_error& error) {
    threw = true;
    CHECK(std::string(error.what()).find("qwen3-tts") != std::string::npos,
          "Base points at the registry model");
  }
  CHECK(threw, "the registry-pinned Base is rejected");
  threw = false;
  try {
    gufo::models::qwen3_tts::source::Resolve(
        "Qwen/some-other-model", ext::ModelSourceHub{
                                     .api = [](std::string_view) {
                                       return std::string("{}");
                                     },
                                     .file = nullptr,
                                 });
  } catch (const std::runtime_error&) {
    threw = true;
  }
  CHECK(threw, "an unrelated Qwen repository is rejected");
}

}  // namespace

int main() {
  TestResolve();
  TestModelId();
  TestRejects();
  if (failures != 0) {
    std::cerr << failures << " failure(s)\n";
    return 1;
  }
  std::cout << "ok\n";
  return 0;
}