# BLM NV Public Land Survey System (PLSS) — PLSS Point

WorldWideView Rust data-source package for `arcgis.ca30235af51b.l1`.

ArcGIS FeatureServer layer 'PLSS Point' from 'BLM NV Public Land Survey System (PLSS)'. Hosted feature containing the PLSS features for the state of Nevada. This includes PLSS Point, Township, Section, Quarter-Quarter, Special Survey, Conflicted Areas, and Meandered Water.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca30235af51b4bbe84716a13c81e5d4a
- Service: https://services1.arcgis.com/KbxwQRRfWyEYLgp4/arcgis/rest/services/BLM_NV_Public_Land_Survey_System_PLSS/FeatureServer
- Layer: `PLSS Point` (`esriGeometryPoint`)
- Owner: `epresley@blm.gov_BLM_EGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
