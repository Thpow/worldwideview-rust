# Smart District Web App — Conduits Points

WorldWideView Rust data-source package for `arcgis.cddff90eaabb.l1`.

ArcGIS FeatureServer layer 'Conduits Points' from 'Smart District Web App_WFL1'. Visualization of the Critical Infrastructure in place to facilitate the Smart City Initiatives of the City of Coral Gables

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cddff90eaabb4901b0b918957c7f64bf
- Service: https://services1.arcgis.com/ug7Y0GY6kYE0tf0p/arcgis/rest/services/Smart_District_Web_App_WFL1/FeatureServer
- Layer: `Conduits Points` (`esriGeometryPoint`)
- Owner: `CGIT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
