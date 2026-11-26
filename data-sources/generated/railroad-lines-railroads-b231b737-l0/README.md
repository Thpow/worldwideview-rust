# Railroad Lines — Railroads

WorldWideView Rust data-source package for `arcgis.b231b7370bbc.l0`.

ArcGIS FeatureServer layer 'Railroads' from 'Railroad Lines'. A line layer showing active and inactive railroad lines in King George County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b231b7370bbc4b0e9a7687a7b338d92e
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/Railroads/FeatureServer
- Layer: `Railroads` (`esriGeometryPolyline`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
