# City of Austin Displacement Risk Areas 2020 — Displacement Risk Areas COA

WorldWideView Rust data-source package for `arcgis.85bfbf0e5597.l0`.

ArcGIS FeatureServer layer 'DisplacementRiskAreas_COA' from 'City of Austin Displacement Risk Areas 2020'. Displacement risk areas calculated using the same methodology as the University of Texas Austin Uprooted report using American Community Survey 2020 5-year estimates data clipped to the City of Austin full purpose jurisdiction. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85bfbf0e55974fbe80b898413c3ad107
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/City_of_Austin_Displacement_Risk_Areas_2020/FeatureServer
- Layer: `DisplacementRiskAreas_COA` (`esriGeometryPolygon`)
- Owner: `hpd_administrator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
