# CDFW Regions: CDFW Regions

WorldWideView Rust data-source package for `arcgis.62faf3cdf574.l0`.

ArcGIS FeatureServer layer 'CDFW Regions' from 'CDFW Regions'. This layer is intended to be used for general allocation of department responsibilities such as environmental review of proposed projects, streambed alteration agreements, threatened and endangered species consultations, law enforcement, and related activities. Jurisdictional assignments of project reviews and Departmental programs may vary from pu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62faf3cdf574427b95c0367d9c750475
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/CDFW_Regions_wm/FeatureServer
- Layer: `CDFW Regions` (`esriGeometryPolygon`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
