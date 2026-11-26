# ND Sewer Network Online PublicView — ND SewerPoint

WorldWideView Rust data-source package for `arcgis.10633e56a708.l0`.

ArcGIS FeatureServer layer 'ND_SewerPoint' from 'ND_SewerNetworkOnline_PublicView'. Wastewater network data (sewer lines, manholes) view for North Dundas for public site. Data is updated as needed. Locations are for general reference only and not a plan of survey. *Be sure to contact Ontario Dig (ON1Call) for before digging https://portal.ontarioonecall.ca/webportal/Account/Login. *

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10633e56a7084508830d8e34af121154
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/ND_SewerNetworkOnline_PublicView/FeatureServer
- Layer: `ND_SewerPoint` (`esriGeometryPoint`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
