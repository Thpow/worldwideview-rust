# KISD_District: KISD_District

WorldWideView Rust data-source package for `arcgis.24afce6bab01.l0`.

ArcGIS FeatureServer layer 'KISD_District' from 'KISD_District'. ISD Boundaries from Texas Education Agency records. Layer is used to visualize surrounds ISDs. Access source data here: https://tea.texas.gov/texas-schools/general-information/school-district-locator/data-download

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24afce6bab014e9ba92ffa05878e8eb8
- Service: https://services2.arcgis.com/9CHraavTCffxXvGX/arcgis/rest/services/KISD_District/FeatureServer
- Layer: `KISD_District` (`esriGeometryPolygon`)
- Owner: `KatyISD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
