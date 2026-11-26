# Florida COVID19 Cases by County vw — Florida COVID Cases

WorldWideView Rust data-source package for `arcgis.d911dd066c92.l0`.

ArcGIS FeatureServer layer 'Florida_COVID_Cases' from 'Florida COVID19 Cases by County_vw'. Current cases for COVID-19 reported by the Florida Department of Health.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d911dd066c924c018729672555b97c9d
- Service: https://services1.arcgis.com/CY1LXxl9zlJeBuRZ/arcgis/rest/services/Florida_COVID19_Cases_by_County_vw/FeatureServer
- Layer: `Florida_COVID_Cases` (`esriGeometryPolygon`)
- Owner: `Epidemiology.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
