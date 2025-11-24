# Changelog

All notable changes to FoxEngine will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2025-11-24

### 🎉 Phase 1 Complete - Minimum Viable Engine

This is the first release of FoxEngine, completing Phase 1 of the roadmap with a functional Minecraft Bedrock server that clients can connect to.

### Added

#### Network Layer (`crates/network`)
- Complete RakNet protocol implementation (UDP)
- Connection handshake (UnconnectedPing, OpenConnectionRequest1/2)
- Frame set encoding/decoding
- ACK/NACK packet handling
- MTU size detection
- Connection state management
- Reliable and unreliable packet transmission
- 9 comprehensive unit tests

#### Protocol Layer (`crates/protocol`)
- Support for Minecraft Bedrock Protocol 860 (v1.21.124)
- JWT token decoding for login chains
- Packet implementations:
  - Login packet
  - PlayStatus packet
  - NetworkSettings packet
  - ResourcePacksInfo packet
  - ResourcePackStack packet
  - StartGame packet (complete with all fields)
  - BiomeDefinitionList packet
  - CreativeContent packet
  - AvailableCommands packet
  - LevelChunk packet (empty chunks)
  - NetworkChunkPublisherUpdate packet
- Batch packet compression/decompression with zlib
- Varint/Varuint encoding/decoding utilities
- 14 comprehensive unit tests

#### ECS Layer (`crates/ecs`)
- Entity Component System foundation
- Entity spawning and despawning
- Thread-safe World implementation with RwLock
- Component trait with blanket implementation
- 6 comprehensive unit tests including concurrency tests

#### World Layer (`crates/world`)
- WorldManager structure
- Chunk data structures (foundation for Phase 2)
- Basic manager implementation

#### Runtime Layer (`crates/runtime`)
- Task scheduler using Rayon thread pool
- Configurable worker threads

#### Server Layer (`crates/server`)
- Main GameServer implementation
- Player connection management
- Login flow handling
- Resource pack negotiation
- Spawn sequence (StartGame → BiomeDefinitions → CreativeContent → Commands → Chunks)
- Player entity tracking
- Network event processing

#### Infrastructure
- Cargo workspace with 6 modular crates
- GitHub Actions CI/CD pipeline
  - Multi-platform testing (Ubuntu, Windows, macOS)
  - Clippy linting
  - Rustfmt formatting checks
  - Release and debug builds
  - Docker image building
- Dockerfile for containerized deployment
- Comprehensive documentation (README, CONTRIBUTING, TODO)
- MIT License

### Technical Specifications

- **Protocol Version:** 860
- **Minecraft Version:** 1.21.124
- **Supported Platforms:** Windows, Linux, macOS
- **Rust Version:** 1.75+
- **Async Runtime:** Tokio 1.48
- **Test Coverage:** 29 passing unit tests

### Performance

Initial benchmarks show:
- Memory usage: ~50MB at idle
- Startup time: <500ms
- Stable 20 TPS with single player
- Zero-copy packet handling where possible

### Known Limitations

- World is currently empty (all air blocks)
- No block placement/breaking yet
- No entity spawning (except player)
- No inventory system
- No world generation
- No plugin API

These will be addressed in Phase 2 and beyond.

### Dependencies

Core dependencies:
- `tokio` - Async runtime
- `bytes` - Efficient byte buffer manipulation
- `parking_lot` - Faster RwLock implementation
- `rayon` - Data parallelism
- `serde`/`serde_json` - Serialization
- `tracing` - Structured logging
- `anyhow`/`thiserror` - Error handling
- `flate2` - Zlib compression
- `jsonwebtoken` - JWT decoding
- `base64` - Base64 encoding/decoding

Crypto dependencies:
- `aes`, `cfb8` - AES encryption (for future encryption support)
- `sha2` - SHA256 hashing
- `x25519-dalek`, `ed25519-dalek` - Elliptic curve cryptography

### Development

```powershell
# Build
cargo build --release

# Test
cargo test --workspace

# Run
cargo run --release
```

Server listens on `0.0.0.0:19132` by default.

### Contributors

- FoxEngine Team
- Community contributors (thank you!)

---

[unreleased]: https://github.com/Fox-IN-Studio/FoxEngine/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Fox-IN-Studio/FoxEngine/releases/tag/v0.1.0
