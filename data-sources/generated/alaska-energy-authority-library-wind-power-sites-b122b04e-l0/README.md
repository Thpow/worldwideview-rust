# Alaska Energy Authority Library — Wind Power Sites

WorldWideView Rust data-source package for `arcgis.b122b04ec1e6.l0`.

ArcGIS FeatureServer layer 'Wind Power Sites' from 'Alaska Energy Authority Library'. Energy and utilities data from the Alaska Energy Authority, Alaska Energy Data Gateway.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b122b04ec1e64ed08ada789f840c4379
- Service: https://services2.arcgis.com/0DjevcWawQ1dy3il/arcgis/rest/services/AlaskaEnergyAuthority_Vectors/FeatureServer
- Layer: `Wind Power Sites` (`esriGeometryPoint`)
- Owner: `DCRAOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
