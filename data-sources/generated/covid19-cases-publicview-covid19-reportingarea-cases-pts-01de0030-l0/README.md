# COVID19 Cases PublicView — COVID19 Reporting Area Cases pts

WorldWideView Rust data-source package for `arcgis.01de0030fafd.l0`.

ArcGIS FeatureServer layer 'COVID19_ReportingArea_Cases_pts' from 'COVID19_Cases_PublicView'. COVID-19 cases impact in the cities, postal communities and county-wide in Bastrop County, TX.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01de0030fafd4f02a1b6d079ac66fc41
- Service: https://services3.arcgis.com/wdTkTU0MdZbNBEZy/arcgis/rest/services/COVID19_Cases_PublicView/FeatureServer
- Layer: `COVID19_ReportingArea_Cases_pts` (`esriGeometryPoint`)
- Owner: `Admin_BasCoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
