# track view — track

WorldWideView Rust data-source package for `arcgis.275b991090ee.l0`.

ArcGIS FeatureServer layer 'track' from 'track_v2_view'. Tropical cyclone tracks (sourced from the Bureau of Meterology). This layer is available in the Australian Tree Crop Map: Severe Weather App, for full functionality please launch the app here: https://experience.arcgis.com/experience/d05d3a711d32406c8295b4f864c6bc34/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=275b991090ee46a0aefebeba49bdad9b
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/track_v2_view/FeatureServer
- Layer: `track` (`esriGeometryPolyline`)
- Owner: `AARSC_UNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
