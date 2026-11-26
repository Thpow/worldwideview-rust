# MTA ORE Properties - External Use — Rail Crossing Locations

WorldWideView Rust data-source package for `arcgis.c9e8fa234c54.l2`.

ArcGIS FeatureServer layer 'RailCrossingLocations' from 'MTA_ORE_Properties_-_External_Use'. Map and layers displaying new (draft) MTA ORE layers - includes easements, drainage, rights-of-way, franchise, grade crossings, and MTA-owned areas. Updated 11/4/22 to include modification to the Hagerstown P&R parcel/lease

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9e8fa234c544547a3f5f41f13102468
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/MTA_ORE_Properties_-_External_Use/FeatureServer
- Layer: `RailCrossingLocations` (`esriGeometryPoint`)
- Owner: `joseph.gann`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
