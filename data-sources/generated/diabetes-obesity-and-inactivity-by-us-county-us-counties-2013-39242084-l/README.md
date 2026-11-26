# Diabetes, Obesity, and Inactivity by US County — US Counties 2013

WorldWideView Rust data-source package for `arcgis.392420848e63.l0`.

ArcGIS FeatureServer layer 'US_Counties_2013' from 'Diabetes, Obesity, and Inactivity by US County'. This layer contains data about obesity, diabetes, and physical inactivity prevalence for adults in the United States, by County. The data vintage is 2013 and comes from the Centers for Disease Control and Prevention (CDC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=392420848e634079bc7d0648586e818f
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Counties_Obesity_Inactivity_Diabetes_2013/FeatureServer
- Layer: `US_Counties_2013` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
