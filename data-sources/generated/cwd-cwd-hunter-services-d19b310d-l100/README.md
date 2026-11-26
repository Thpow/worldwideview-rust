# CWD — CWD Hunter Services

WorldWideView Rust data-source package for `arcgis.d19b310d50e0.l100`.

ArcGIS FeatureServer layer 'CWD Hunter Services' from 'CWD'. The CWD feature service contains layers for CWD Hunter Services, the CWD Established Area, and CWD Disease Management Areas (DMA), including a layer for DMAs for each hunting season.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d19b310d50e04d88b5e3e0faeee75a78
- Service: https://services1.arcgis.com/k8yxvICm95iIFicb/arcgis/rest/services/CWD/FeatureServer
- Layer: `CWD Hunter Services` (`esriGeometryPoint`)
- Owner: `PAGameCommissionGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
