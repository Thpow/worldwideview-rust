# Growing Degree Days — NJ County Boundaries

WorldWideView Rust data-source package for `arcgis.891967343dca.l0`.

ArcGIS FeatureServer layer 'NJ County Boundaries' from 'Growing Degree Days_WFL1'. The number of growing degree days per year is used to estimate the growth and development of plants (or insects) during the growing season. Higher numbers of growing-degree days indicate longer and warmer growing conditions. As growth occurs only when temperature exceeds a species’ base temperature (for example, 50°F), the number of days times the 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=891967343dca414983ba866c0a33226a
- Service: https://services1.arcgis.com/ze0XBzU1FXj94DJq/arcgis/rest/services/Growing_Degree_Days_WFL1/FeatureServer
- Layer: `NJ County Boundaries` (`esriGeometryPolygon`)
- Owner: `ljmarxen_rutgers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
