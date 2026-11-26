# GIS Final Project Corneliu Burca — Earthquakes

WorldWideView Rust data-source package for `arcgis.bbabe498ce32.l0`.

ArcGIS FeatureServer layer 'Earthquakes' from 'GISFinalProjectCorneliuBurca_WFL1'. This is a study of seismic activity in the state of Alaska. While earthquakes are typical along the Aleutian islands, this study attempts to show that additional activity should be expected in the central part of the state

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bbabe498ce324d69a970641e22e34067
- Service: https://services1.arcgis.com/HmwnYiJTBZ4UkySc/arcgis/rest/services/GISFinalProjectCorneliuBurca_WFL1/FeatureServer
- Layer: `Earthquakes` (`esriGeometryPoint`)
- Owner: `cburca_CMU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
