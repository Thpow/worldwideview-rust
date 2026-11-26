# County Health Rankings 2024 — Nation

WorldWideView Rust data-source package for `arcgis.76246cfea2f3.l0`.

ArcGIS FeatureServer layer 'Nation' from 'County Health Rankings 2024'. This feature layer contains 2024 County Health Rankings & Roadmaps data for counties, states, and the nation. Included are measures of Health Factors (e.g., Uninsured, Children in Poverty, Physical Inactivity) & Health Outcomes (e.g., Life Expectancy, Low Birth Weight).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76246cfea2f346b99f39c038d39967a8
- Service: https://services.arcgis.com/HRPe58bUyBqyyiCt/arcgis/rest/services/County_Health_Rankings_2024_Test_2/FeatureServer
- Layer: `Nation` (`esriGeometryPolygon`)
- Owner: `UWPHI_CountyHealthRankings`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
