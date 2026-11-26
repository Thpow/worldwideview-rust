# Land Use Overlays — Willamette Greenway

WorldWideView Rust data-source package for `arcgis.4b410110b666.l1`.

ArcGIS FeatureServer layer 'Willamette Greenway' from 'Land Use Overlays'. Reference overlays for use by Land Use Planners

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b410110b6664217a4b0356d21723035
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/LandUseOverlays/FeatureServer
- Layer: `Willamette Greenway` (`esriGeometryPolyline`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
