# Feature layers for RE map — State

WorldWideView Rust data-source package for `arcgis.4911ef2b4a27.l67`.

ArcGIS FeatureServer layer 'State' from 'Feature layers for RE map'. Map to be updated with new SHOTS data on a regular basis

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4911ef2b4a274e9da6c97a075e68736c
- Service: https://services1.arcgis.com/CY1LXxl9zlJeBuRZ/arcgis/rest/services/UpdateThisMapNew/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `vaccine.exemptions_FDOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
