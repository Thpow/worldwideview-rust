# Railroads — Streets

WorldWideView Rust data-source package for `arcgis.5cd2634c6f27.l0`.

ArcGIS FeatureServer layer 'Streets' from 'Railroads'. Railroads in Rock Island County, IL

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cd2634c6f274e15884ecb141c4c4731
- Service: https://gis.rockislandcountyil.gov/arcgis/rest/services/Hosted/TransportationCo/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `thirty34jb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
