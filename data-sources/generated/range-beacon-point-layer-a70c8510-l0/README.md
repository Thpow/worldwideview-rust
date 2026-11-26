# Range Beacon — Point layer

WorldWideView Rust data-source package for `arcgis.a70c8510feb2.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Range Beacon'. Approximate Location of the Range Beacon on Cedar Point East, just west of Dauphin Island Bridge.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a70c8510feb24dc4ab1657f128d7bb42
- Service: https://services7.arcgis.com/jcVUvxpWnajErgCr/arcgis/rest/services/Range_Beacon/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `rrigby_ALDCNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
