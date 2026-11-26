# SD Sewer Network Online PublicView — SD SewerPoint

WorldWideView Rust data-source package for `arcgis.7deac2ed3071.l0`.

ArcGIS FeatureServer layer 'SD_SewerPoint' from 'SD_SewerNetworkOnline_PublicView'. Sanitary water network data (Sanitary lines, manholes) view for South Dundas for public site. Data is updated as needed. Locations are for general reference only and not a plan of survey. *Be sure to contact Ontario Dig (ON1Call) for before digging https://portal.ontarioonecall.ca/webportal/Account/Login. *

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7deac2ed307147168a31166b40757ad6
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/SD_SewerNetworkOnline_PublicView/FeatureServer
- Layer: `SD_SewerPoint` (`esriGeometryPoint`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
