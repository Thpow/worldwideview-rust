# Electric Poles

WorldWideView Rust data-source package for `arcgis.f4301bc34150.l0`.

ArcGIS FeatureServer layer 'Electric Poles' from 'Electric Poles'. To the best knowledge of City of Dublin OH, USA staff, these are the electric poles in and around the City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4301bc341504fb08d73ce27e032614b
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Electric_Poles/FeatureServer
- Layer: `Electric Poles` (`esriGeometryPoint`)
- Owner: `DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
