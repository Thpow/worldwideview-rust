# Cairns Evacuation Routes

WorldWideView Rust data-source package for `arcgis.b593228394fd.l1`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Cairns Evacuation Routes'. Evacuation routes created by Cairns Regional Council.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b593228394fd4d209dbe2c61d96a84f3
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Evacuation_Routes/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
