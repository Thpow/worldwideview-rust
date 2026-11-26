# Water Network — Wtr System Valves

WorldWideView Rust data-source package for `arcgis.9176a0c42a3a.l0`.

ArcGIS FeatureServer layer 'WtrSystemValves' from 'Water Network'. This dataset contains Water utility network related layers for the City of Port Coquitlam.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9176a0c42a3a4fb3a1f7e15628a59ba2
- Service: https://services9.arcgis.com/nz97KciUs5nOw64q/arcgis/rest/services/Water_Network/FeatureServer
- Layer: `WtrSystemValves` (`esriGeometryPoint`)
- Owner: `kana_poco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
