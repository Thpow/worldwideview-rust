# County Boundaries (Wastewater Surveillance Power BI Dashboard) — County Boundaries

WorldWideView Rust data-source package for `arcgis.72053ca57994.l0`.

ArcGIS FeatureServer layer 'County Boundaries' from 'County Boundaries (Wastewater Surveillance Power BI Dashboard)'. This feature layer is used on the COVID-19 Wastewater internal and public facing Power BI dashboards. It depicts county boundaries within the state of Washington.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72053ca579944a6181549b6bff0b7eda
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/County_Boundaries/FeatureServer
- Layer: `County Boundaries` (`esriGeometryPolygon`)
- Owner: `Phillip.Schuld@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
