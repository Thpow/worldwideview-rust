# YTD_CRIME_WM: YTD_CRIME_WM

WorldWideView Rust data-source package for `arcgis.cd594c082591.l0`.

ArcGIS FeatureServer layer 'YTD_CRIME_WM' from 'YTD_CRIME_WM'. Data source for the TPS Crime App YTD application. This dataset displays the anonymized locations where crime has occurred in the City of Toronto for the current year. Data is accurate as of the previous day. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd594c082591479887f54eef41394b36
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/YTD_CRIME_WM/FeatureServer
- Layer: `YTD_CRIME_WM` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
