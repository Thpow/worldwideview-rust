# Debris_Overview_Map_WFL1: Roads

WorldWideView Rust data-source package for `arcgis.9d19e6abcaf0.l31`.

ArcGIS FeatureServer layer 'Roads' from 'Debris_Overview_Map_WFL1'. Interactive map of current debris collection areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d19e6abcaf04e5293b12d1bd623af40
- Service: https://services2.arcgis.com/bq6iDns9MIfh8cn1/arcgis/rest/services/Debris_Overview_Map_WFL1/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `anthony.vallone`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
