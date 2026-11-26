# Partner Sites

WorldWideView Rust data-source package for `arcgis.e6af75fb5e50.l0`.

ArcGIS FeatureServer layer 'Partner_Sites' from 'partner_sites_2022_2023_view_all'. SHIP 2022 and 2023 local public health (LPH) partner sites. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6af75fb5e504b72b2a1dc8f283fc2f3
- Service: https://services1.arcgis.com/RQG3sksSXcoDoIfj/arcgis/rest/services/partner_sites_2022_2023_view_all/FeatureServer
- Layer: `Partner_Sites` (`esriGeometryPoint`)
- Owner: `U_of_M_guest3_MDH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
