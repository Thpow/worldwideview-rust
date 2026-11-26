# Wastewater Treatment Plant Service Areas July 2025 (Colored by Viral Activity Level) view — WWS

WorldWideView Rust data-source package for `arcgis.e9dd9e80065d.l0`.

ArcGIS FeatureServer layer 'WWS Service Areas' from 'Wastewater Treatment Plant Service Areas July 2025 (Colored by Viral Activity Level) view'. This web layer is used on the Respiratory Disease Surveillance Wastewater internal and public facing Power BI dashboards. It is updated as needed, when new wastewater collection sites are added to the DOH WAWBE program. Wastewater treatment plant service areas are colored based on the SARS-CoV-2 Wastewater Viral Activity Level (WVAL).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9dd9e80065d45b48666560242b6155e
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/Wastewater_Treatment_Plant_Service_Areas_July_2025_(Colored_by_Percentage_Category)_view/FeatureServer
- Layer: `WWS Service Areas` (`esriGeometryPolygon`)
- Owner: `Phillip.Schuld@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
