# partner sites all

WorldWideView Rust data-source package for `arcgis.b11531d11ab0.l0`.

ArcGIS FeatureServer layer 'partner_sites_all' from 'partner_sites_all'. This feature layer was created by merging 2023 partner sites and 2024 partner sites. The purpose of creating the this feature layer is to use this as the root partner sites layer in the 2023-2024 SHIP App, as well as append future partner site records to this dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b11531d11ab04c39a36c3817dca53ffd
- Service: https://services1.arcgis.com/RQG3sksSXcoDoIfj/arcgis/rest/services/partner_sites_all/FeatureServer
- Layer: `partner_sites_all` (`esriGeometryPoint`)
- Owner: `U_of_M_guest3_MDH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
