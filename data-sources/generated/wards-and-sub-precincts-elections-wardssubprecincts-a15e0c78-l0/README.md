# Wards and Sub-Precincts — Elections Wards Sub Precincts

WorldWideView Rust data-source package for `arcgis.a15e0c783de2.l0`.

ArcGIS FeatureServer layer 'ELECTIONS_WardsSubPrecincts' from 'Wards and Sub-Precincts'. This layer was created for general use by the Cambridge Election Commission and for public distribution. Cambridge wards and precincts which designate where voters will vote. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a15e0c783de24da7b7d639f5041cfd29
- Service: https://services1.arcgis.com/WnzC35krSYGuYov4/arcgis/rest/services/Wards_and_Sub_Precincts/FeatureServer
- Layer: `ELECTIONS_WardsSubPrecincts` (`esriGeometryPolygon`)
- Owner: `Cambridge_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
