# Higher Wildfire Risk Areas — Fire Station

WorldWideView Rust data-source package for `arcgis.fe19a72acdf2.l0`.

ArcGIS FeatureServer layer 'Fire Station' from 'Higher Wildfire Risk Areas'. EWEB's Public Safety Power Shutoff Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fe19a72acdf24927bc3c12c35fa139ef
- Service: https://services7.arcgis.com/6AM8yPAeyXiPc9eF/arcgis/rest/services/Wildfire_Risk_Area/FeatureServer
- Layer: `Fire Station` (`esriGeometryPoint`)
- Owner: `EWEB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
