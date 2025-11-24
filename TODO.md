# FoxBedrockEngine – Roadmap complète
Roadmap officielle pour atteindre la parité fonctionnelle avec PocketMine-MP, en construisant un moteur Bedrock haute performance en Rust.

---

## 🧱 PHASE 1 — Base du moteur (Minimum viable engine)

### 1.1 – Structure du projet
- Création du workspace Rust
- Crates :
  - `network`
  - `protocol`
  - `ecs`
  - `world`
  - `runtime`
  - `server`
  - `api`
- Tests unitaires initiaux
- CI minimale

### 1.2 – Réseau Bedrock
- Implémentation RakNet (UDP)
- Handshake complet
- Login chain (JWT, signature, décryptage)
- Envoi d’un “Start Game” minimal
- Le client peut se connecter et bouger dans le vide

**Objectif de fin de phase : connexion Bedrock fonctionnelle.**

---

## 🗺 PHASE 2 — Système de monde

### 2.1 – Structure du monde
- Chunks 16×16×Y
- Sections segmentées
- Palette-based blocks
- Compression & sérialisation

### 2.2 – Manipulation des blocs
- GetBlock / SetBlock
- Système d’updates
- Envoi des chunks au joueur

### 2.3 – Mouvement basique
- Gestion collision simple
- Gravité
- Déplacement serveur-side

**Objectif : monde chargé, blocs modifiables, déplacement cohérent.**

---

## 🔌 PHASE 3 — API Plugin minimale

### 3.1 – Plugin Loader
- Format plugin
- Lifecycle : on_load, on_enable, on_disable

### 3.2 – EventBus
- PlayerJoinEvent
- PlayerMoveEvent
- BlockBreakEvent
- BlockPlaceEvent

### 3.3 – Commandes
- Système de commandes
- `/say`
- `/tp`
- `/gamemode`

**Objectif : premiers plugins Rust simples.**

---

## 🎮 PHASE 4 — Gameplay Core

### 4.1 – Inventaires
- Inventaire joueur
- Chest inventory
- Item stack
- Metadata items

### 4.2 – Blocks avancés
- BlockStates (orientation, variantes)
- Block Entities :
  - Coffres
  - Furnaces
  - Signs
  - Beds

### 4.3 – Entités
- Joueur complet
- Entité item
- Mobs basiques (Pig, Zombie)
- Déplacements serveur
- Début d’IA

### 4.4 – Packets complets
- Actions joueur
- Animation
- Interactions blocs
- Synchronisation serveur <-> client

**Objectif : expérience de jeu proche PocketMine sans plugins.**

---

## 🔥 PHASE 5 — Redstone (Optionnelle mais supérieure à PMMP)

### 5.1 – Système Redstone
- Graphe électrique
- Propagation des signaux
- Logic gates internes
- Repeaters / Comparators
- Torch burnout

**Objectif : Redstone réelle, un avantage sur PocketMine.**

---

## 🌍 PHASE 6 — Génération de monde

### 6.1 – Bruit
- Perlin
- OpenSimplex
- FastNoise

### 6.2 – Surfaces & biomes

### 6.3 – Caves

### 6.4 – Structures
- Villages
- Temples
- Ruines

**Objectif : génération de monde similaire à PocketMine.**

---

## ⚙️ PHASE 7 — API complète PocketMine

### 7.1 – Événements complets
- Events players (Interact, Drop, Respawn…)
- Events blocs avancés
- Events entités
- Events inventaires
- Events réseau
- Events serveur

### 7.2 – Scheduler
- Tasks Sync
- Tasks Async
- Delayed Tasks
- Repeating Tasks

### 7.3 – Permissions
- Nœuds hiérarchiques
- Permissions par groupe
- Permissions par commande

### 7.4 – Resource Packs / Behavior Packs
- Distribution
- Hashing
- Pack enforcement

**Objectif : équivalent 1:1 à l’API PocketMine.**

---

## 💾 PHASE 8 — Compatibilité avancée

### 8.1 – LevelDB complet
- Compression
- Gestion du chunk caching

### 8.2 – Gameticks avancés
- Random ticks
- Crops
- Feu
- Liquides

### 8.3 – Particles
- API de particules
- Effets basiques

### 8.4 – Anti-cheat minimal

**Objectif : stabilité comparable à PocketMine stable.**

---

## 🧩 PHASE 9 — API avancée (supérieure à PocketMine)

### 9.1 – ECS exposé aux plugins
### 9.2 – Hot reload de plugins
### 9.3 – Plugins WASM sandboxés
### 9.4 – API de pathfinding
### 9.5 – API de requêtes (façon GraphQL pour le monde)

**Objectif : dépasser PocketMine en modernité et performance.**

---

## 🛠 PHASE 10 — Scalabilité & Multi-serveur

### 10.1 – Instances multiples
- Auto-scaling
- Shared world state

### 10.2 – Proxy interne
- Waterdog-like
- Teleport inter-serveur

### 10.3 – Synchronisation
- Inventaires cross-server
- État joueur partagé

### 10.4 – Multi-thread complet
- World workers
- Network thread isolated
- AI threads
- Job system optimisé

**Objectif final : ce que PocketMine ne fera jamais en PHP.**

---

# 🎯 Objectif final
Un moteur Bedrock Rust :

- 100% compatible PocketMine
- 10x plus rapide
- Multi-thread réel
- Scalable
- Moderne et propre
- API complète pour plugins

---

# 📌 Statut du projet
*(Dernière mise à jour: 24 novembre 2025)*

- [x] **Phase 1** ✅ - **COMPLÈTE** (Base du moteur + MVP)
  - ✅ Structure du workspace Rust
  - ✅ Implémentation RakNet (UDP) complète
  - ✅ Handshake fonctionnel
  - ✅ Login chain (JWT, décodage)
  - ✅ Start Game minimal
  - ✅ Connexion client fonctionnelle
  - ✅ Tests unitaires (29 tests)
  - ✅ CI minimale (GitHub Actions)
- [ ] Phase 2 - Système de monde
- [ ] Phase 3 - API Plugin minimale
- [ ] Phase 4 - Gameplay Core
- [ ] Phase 5 - Redstone (Optionnelle)
- [ ] Phase 6 - Génération de monde
- [ ] Phase 7 - API complète PocketMine
- [ ] Phase 8 - Compatibilité avancée
- [ ] Phase 9 - API avancée
- [ ] Phase 10 - Scalabilité & Multi-serveur

## 🎉 Phase 1 - Résumé des accomplissements

La Phase 1 est maintenant **complète** ! Le moteur dispose de :

### Infrastructure
- Workspace Cargo avec 6 crates modulaires
- Architecture propre et maintenable
- Configuration optimisée pour release

### Réseau
- Protocole RakNet complet (UDP)
- Gestion des connexions client
- Handshake 3-way fonctionnel
- Frame encoding/decoding
- ACK/NACK handling
- MTU detection

### Protocole Bedrock
- Support du protocole 860 (Minecraft 1.21.124)
- Décodage JWT des login chains
- NetworkSettings packet
- PlayStatus packets
- ResourcePacks flow complet
- StartGame packet avec tous les champs requis
- Biome definitions
- Creative content
- Available commands
- Chunk packets (vide pour l'instant)

### Tests & Qualité
- 29 tests unitaires passants
- Tests pour network, protocol, et ecs
- CI/CD automatisé avec GitHub Actions
- Tests multi-plateforme (Windows, Linux, macOS)
- Clippy et fmt intégrés

### Documentation
- README.md complet
- CONTRIBUTING.md pour les contributeurs
- Dockerfile pour déploiement
- TODO.md (roadmap détaillée)

### Résultat
**Un client Bedrock peut maintenant se connecter et se déplacer dans le vide !** 🎮

Prochaine étape : **Phase 2** - Implémentation du système de monde avec chunks réels.

---

# 📝 Licence
À définir (MIT conseillé pour un moteur).