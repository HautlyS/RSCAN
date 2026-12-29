# RSCAN

Reconstrução 3D a partir de scans LiDAR/fotogrametria do iPhone:
captura no iOS, processamento de nuvem de pontos no desktop.

## Estrutura

- `rscan-ios/` — app iOS (Swift/ARKit): captura LiDAR e fotogrametria,
  segmentação de cômodos, exportação. Ver `docs/01_IOS_SCANNING_LAYER.md`.
- `rscan-desktop/` — app desktop Tauri 2 + Vue 3 + Three.js: carrega
  nuvens de pontos PLY (ASCII), voxel downsample e remoção de outliers
  (`src-tauri/src/point_cloud.rs`), visualização 3D.
- `docs/` — arquitetura e desenho de cada etapa
  (`RSCAN_ARCHITECTURE.md`, `02_POINT_CLOUD_PROCESSING.md`,
  `03_ROOF_RECONSTRUCTION.md`, `04_ROOM_SEGMENTATION.md`).

## Rodar o desktop

Pré-requisitos: Rust, Node.js 18+ e dependências do Tauri
(https://tauri.app/start/prerequisites/).

```bash
git clone https://github.com/HautlyS/RSCAN.git
cd RSCAN/rscan-desktop
npm install
npm run tauri dev
```

> Nota: clones antigos são enormes porque `src-tauri/target/` (saída
> de build) foi versionado. Ele foi removido do índice e entrou no
> `.gitignore`; o histórico antigo continua pesado até uma reescrita
> (ex.: `git filter-repo`) ser feita em conjunto.
