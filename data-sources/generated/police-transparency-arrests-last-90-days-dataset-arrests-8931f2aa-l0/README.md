# Police Transparency - Arrests - Last 90 Days (Dataset) — Arrests

WorldWideView Rust data-source package for `arcgis.8931f2aae8f4.l0`.

ArcGIS FeatureServer layer 'Arrests' from 'Police Transparency - Arrests - Last 90 Days (Dataset)'. This dataset provides demographic information related to recent arrests made in the past 90 days by the Tempe Police Department. Demographic fields include race and ethnicity, age range at the time of arrest, and gender for each party. This feature supports specific dashboards on recent arrests. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8931f2aae8f44e9786d6398c4bdc6151
- Service: https://services.arcgis.com/lQySeXwbBg53XWDi/arcgis/rest/services/DTI_Arrests/FeatureServer
- Layer: `Arrests` (`esriGeometryPoint`)
- Owner: `TempeData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
