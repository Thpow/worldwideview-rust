# Drought 2000 — Mil Installations

WorldWideView Rust data-source package for `arcgis.004446228dfa.l0`.

ArcGIS FeatureServer layer 'Mil_Installations' from 'Drought_2000_WFL1'. Drought Monitor Map 2000

- ArcGIS item: https://www.arcgis.com/home/item.html?id=004446228dfa44fe8fe233f4e8d5e6a5
- Service: https://services1.arcgis.com/CDe8d2aaeFz4FBy6/arcgis/rest/services/Drought_2000_WFL1/FeatureServer
- Layer: `Mil_Installations` (`esriGeometryPolygon`)
- Owner: `jtbynum_NMSU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
