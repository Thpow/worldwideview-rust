# OCS Withdrawal Areas

WorldWideView Rust data-source package for `arcgis.4bc59b53f6cf.l6`.

ArcGIS FeatureServer layer 'OCS Withdrawal Areas' from 'OCS Withdrawal Areas'. Areas which have been temporarily or permanently withdrawn from Outer Continental Shelf leasing for one or all of the resources that BOEM manages. These resources include leasing for oil, gas, sand, minerals, or renewable energy.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bc59b53f6cf44a1a4a5fe5174ffa6fa
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/OCS_Withdrawal_Areas/FeatureServer
- Layer: `OCS Withdrawal Areas` (`esriGeometryPolygon`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
