# Farms

WorldWideView Rust data-source package for `arcgis.3bc6faf01c43.l0`.

ArcGIS FeatureServer layer 'Farms_V2' from 'Farms'. An updated farms layer including Klipspringer & Selati Link. Boundaries updated using the Surveyor General Proclamation Diagram. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3bc6faf01c434c79b3f2d561c8564b8e
- Service: https://services5.arcgis.com/ysLjTFICU52WWuY9/arcgis/rest/services/Farms_V2/FeatureServer
- Layer: `Farms_V2` (`esriGeometryPolygon`)
- Owner: `Steven_Seager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
