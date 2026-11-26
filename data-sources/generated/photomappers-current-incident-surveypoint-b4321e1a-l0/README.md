# Photo Mappers Current Incident — surveyPoint

WorldWideView Rust data-source package for `arcgis.b4321e1a553a.l0`.

ArcGIS FeatureServer layer 'surveyPoint' from 'PhotoMappers Current Incident'. A view of PhotoMappers Crowdsourced Photos filtered to the current or most recent incident. Photos have been vetted. Use this view layer to leverage the most recent crowdsourced incident photos.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4321e1a553a4d70902dee91fdcd736a
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/2020_Disasters_Crowdsourced_Photos_Current_Incident/FeatureServer
- Layer: `surveyPoint` (`esriGeometryPoint`)
- Owner: `napsgCS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
