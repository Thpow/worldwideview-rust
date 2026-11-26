# Affected States — Drought Monitor

WorldWideView Rust data-source package for `arcgis.a31a19fae581.l0`.

ArcGIS FeatureServer layer 'Drought Monitor' from 'Affected States_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a31a19fae5814c99a5e6b6ff5e80bf6f
- Service: https://services1.arcgis.com/6ItOFXGFmdtfeOZb/arcgis/rest/services/Affected_States_WFL1/FeatureServer
- Layer: `Drought Monitor` (`esriGeometryPolygon`)
- Owner: `asb21005_connecticut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
