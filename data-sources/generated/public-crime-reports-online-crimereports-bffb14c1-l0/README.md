# Public Crime Reports — Online Crime Reports

WorldWideView Rust data-source package for `arcgis.bffb14c15219.l0`.

ArcGIS FeatureServer layer 'Online_CrimeReports' from 'Public_Crime_Reports'. Crime layer for public consumption

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bffb14c152194f6ca4d9cbbf3ad163c0
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/Public_Crime_Reports/FeatureServer
- Layer: `Online_CrimeReports` (`esriGeometryPoint`)
- Owner: `kthomas2@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
