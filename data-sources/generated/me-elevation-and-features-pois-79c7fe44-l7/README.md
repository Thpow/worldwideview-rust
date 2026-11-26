# ME elevation and features — POIs

WorldWideView Rust data-source package for `arcgis.79c7fe441f37.l7`.

ArcGIS FeatureServer layer 'POIs' from 'ME elevation and features'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79c7fe441f37437eb409f3caeeb391d7
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/ME_elevation_and_features/FeatureServer
- Layer: `POIs` (`esriGeometryPoint`)
- Owner: `rglass4_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
