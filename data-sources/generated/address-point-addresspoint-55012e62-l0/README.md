# Address Point

WorldWideView Rust data-source package for `arcgis.55012e62c57a.l0`.

ArcGIS FeatureServer layer 'AddressPoint' from 'Address Point'. The State of Ohio Location Based Response System (LBRS) Address_Points data set is a spatially accurate representation of all certified addresses within Delaware County Ohio. The data is maintained by Delaware County Auditor's GIS Office. The Address_Points indicate the location of the building centroid. The Address_Points layer is intended to supp

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55012e62c57a439598d10b94458ab88f
- Service: https://services2.arcgis.com/ziXVKVy3BiopMCCU/arcgis/rest/services/Address_Point/FeatureServer
- Layer: `AddressPoint` (`esriGeometryPoint`)
- Owner: `delcoa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
