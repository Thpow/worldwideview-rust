# Smcmud public view — Streets

WorldWideView Rust data-source package for `arcgis.dd1beb47a5c9.l2`.

ArcGIS FeatureServer layer 'Streets' from 'SMCMUD_public_view'. SMCMUD District Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd1beb47a5c946a09d08a9fbf582b196
- Service: https://services8.arcgis.com/GMTk2nwk5uIyuDun/arcgis/rest/services/SMCMUD_public_view/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `ljahn@cobbfendley.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
