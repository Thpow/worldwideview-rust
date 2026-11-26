# Solent Shapefiles — AB2 Water Resources

WorldWideView Rust data-source package for `arcgis.f8e29c31e474.l0`.

ArcGIS FeatureServer layer 'AB2_Water_Resources' from 'Solent_Shapefiles'. Features and Benefits mapped during workshop 1 and 2 in the Solent for the Sea the Value project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f8e29c31e47442f2867a002b27f097c7
- Service: https://services8.arcgis.com/BuDSiwZVG3gNaQUz/arcgis/rest/services/Solent_Shapefiles/FeatureServer
- Layer: `AB2_Water_Resources` (`esriGeometryPolygon`)
- Owner: `kate.gormley_abdn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
