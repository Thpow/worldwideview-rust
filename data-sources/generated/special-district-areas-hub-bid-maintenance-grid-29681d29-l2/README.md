# Special District Areas Hub — BID Maintenance Grid

WorldWideView Rust data-source package for `arcgis.29681d297959.l2`.

ArcGIS FeatureServer layer 'BID Maintenance Grid' from 'Special_District_Areas_Hub'. Map of City of Reno, NV with special districts and areas -- Opportunity Zones, Business Improvement District (BID, in downtown), Community Development Special Assessment District (SAD), Redevelopment Agency Districts 1 and 2, Tourism Improvement Districts, and Sanitary Reimbursement Areas (Golden Meadows, McCarran and Stanharrah). Updated July 2018

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29681d2979594dedaba3ac41692643cf
- Service: https://services5.arcgis.com/RjM4BJrv5ZkqP4XC/arcgis/rest/services/Special_District_Areas_Hub/FeatureServer
- Layer: `BID Maintenance Grid` (`esriGeometryPolyline`)
- Owner: `gisadmin_cityofreno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
