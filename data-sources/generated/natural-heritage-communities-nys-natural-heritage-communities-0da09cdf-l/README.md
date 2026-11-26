# NYS Natural Heritage Communities

WorldWideView Rust data-source package for `arcgis.0da09cdf37d5.l0`.

ArcGIS FeatureServer layer 'NYS Natural Heritage Communities' from 'Natural Heritage Communities'. To create a digital representation of the locations of significant natural communities, for use in biodiversity conservation, natural resource and land management, land use planning, and project and permit screening and review. Data are also used for academic and applied research.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0da09cdf37d549b1be9add9b522ee505
- Service: https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Natural_Heritage_Communities/FeatureServer
- Layer: `NYS Natural Heritage Communities` (`esriGeometryPolygon`)
- Owner: `srvDECGISPub@srv_cld.ny.gov_nysdec`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
