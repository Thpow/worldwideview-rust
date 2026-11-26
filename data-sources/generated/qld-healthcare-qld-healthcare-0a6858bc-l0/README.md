# qld healthcare

WorldWideView Rust data-source package for `arcgis.0a6858bca238.l0`.

ArcGIS FeatureServer layer 'qld_healthcare' from 'qld_healthcare'. This Queensland wide dataset provides generalised information for topographical mapping purposes. To provide digital data displaying the location of major infrastructure used in the delivery of defence, correctional services, education, health, power generation, refining, sugar mills, water and sewage treatment and other major industries. The prima

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a6858bca23847f3bfeac545d5c3f4cf
- Service: https://services1.arcgis.com/0BLakgVcDpWpuh4i/arcgis/rest/services/qld_healthcare/FeatureServer
- Layer: `qld_healthcare` (`esriGeometryPoint`)
- Owner: `s4708864_UQmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
