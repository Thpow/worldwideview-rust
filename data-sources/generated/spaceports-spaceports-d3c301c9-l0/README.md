# Spaceports

WorldWideView Rust data-source package for `arcgis.d3c301c99c52.l0`.

ArcGIS FeatureServer layer 'Spaceports' from 'Spaceports'. This layer’s use case is for medium and small-scale maps, which would benefit from the inclusion of the approximate location of spaceport facilities. It should not be used for navigational or surveying purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3c301c99c524a9d8a46f0b5baf1da7b
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Spaceports/FeatureServer
- Layer: `Spaceports` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
