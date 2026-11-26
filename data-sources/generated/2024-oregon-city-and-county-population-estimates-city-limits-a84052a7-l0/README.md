# 2024 Oregon City and County Population Estimates — City Limits

WorldWideView Rust data-source package for `arcgis.a84052a79e85.l0`.

ArcGIS FeatureServer layer 'City Limits' from '2024 Oregon City and County Population Estimates'. 2024 population estimates from the Portland State University (PSU) Population Research Center (PRC) joined to 2024 city limits and 2020 U.S. Census counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a84052a79e85473d9bf87a1891c05acc
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/2024_Oregon_City_and_County_Population_Estimates/FeatureServer
- Layer: `City Limits` (`esriGeometryPolygon`)
- Owner: `org.admin_LPRO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
