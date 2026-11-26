# Business Improvement Districts — Merchant BID

WorldWideView Rust data-source package for `arcgis.c69cf0428d7d.l0`.

ArcGIS FeatureServer layer 'Merchant BID' from 'Business Improvement Districts'. Merchant, Property, and Tourism Business Improvement Districts (BIDs) as separate sub-layers. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c69cf0428d7d49599e6a8da8df62dc94
- Service: https://services6.arcgis.com/yCArG7wGXGyWLqav/arcgis/rest/services/Business_Improvement_Districts/FeatureServer
- Layer: `Merchant BID` (`esriGeometryPolygon`)
- Owner: `arcgis_clb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
