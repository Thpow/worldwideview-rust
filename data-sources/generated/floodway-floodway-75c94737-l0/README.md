# floodway: floodway

WorldWideView Rust data-source package for `arcgis.75c94737aa9f.l0`.

ArcGIS FeatureServer layer 'floodway' from 'floodway'. These data were collected and derived by the North Carolina Floodplain Mapping Program (www.ncfloodmaps.com) as part of its effort to modernize FEMA Flood Insurance Rate Maps (FIRM) statewide. The North Carolina Floodplain Mapping Program was established through a Cooperating Technical State (CTS) agreement with FEMA in response to the extensive da

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75c94737aa9f447fb12c63fa315a7fa3
- Service: https://services3.arcgis.com/NwIC4HArqo0JlKGT/arcgis/rest/services/floodway/FeatureServer
- Layer: `floodway` (`esriGeometryPolygon`)
- Owner: `gis_madcotax`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
