# Web Tax Parcel — Civil Divisions

WorldWideView Rust data-source package for `arcgis.15de99a5fe90.l0`.

ArcGIS FeatureServer layer 'Civil Divisions' from 'Web Tax Parcel'. Waukesha County Tax Parcel View

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15de99a5fe904f5e857d8ba56e944f97
- Service: https://gis.waukeshacounty.gov/host/rest/services/Web_Tax_Parcel/FeatureServer
- Layer: `Civil Divisions` (`esriGeometryPolygon`)
- Owner: `waukco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
