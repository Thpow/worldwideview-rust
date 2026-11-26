# Drainage — Bridge Reduction

WorldWideView Rust data-source package for `arcgis.de88c24d31f7.l16`.

ArcGIS FeatureServer layer 'Bridge_Reduction' from 'Drainage'. Madison County Engineer Drainage

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de88c24d31f740e8b10b26d3d3210228
- Service: https://services8.arcgis.com/HCOT30BFUWvevW8A/arcgis/rest/services/Drainage/FeatureServer
- Layer: `Bridge_Reduction` (`esriGeometryPoint`)
- Owner: `veades`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
