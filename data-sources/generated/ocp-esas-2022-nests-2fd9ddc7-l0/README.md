# OCP Esas 2022 — Nests

WorldWideView Rust data-source package for `arcgis.2fd9ddc7250a.l0`.

ArcGIS FeatureServer layer 'Nests' from 'OCP_ESAs 2022'. Environmentally Sensitive Areas 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fd9ddc7250a495c978153b766f6e75f
- Service: https://services3.arcgis.com/PwS5hVLYsEN2U36s/arcgis/rest/services/OCP_ESAs_2022/FeatureServer
- Layer: `Nests` (`esriGeometryPoint`)
- Owner: `AverleeHowie`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
