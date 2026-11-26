# Johnston County NC Parcels 2023

WorldWideView Rust data-source package for `arcgis.e3f4244af978.l0`.

ArcGIS FeatureServer layer 'Johnston_County_NC_Parcels_2023' from 'Johnston County NC Parcels 2023'. This polygon file includes all current property in Johnston County, along with various attributes such as parcel number, ncpin, mapsheet, owner, mailing address, Deed book and page, acreage, and market value.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3f4244af9784452a8ed93f06a353152
- Service: https://services.arcgis.com/rD2ylXRs80UroD90/arcgis/rest/services/Johnston_County_NC_Parcels_2020/FeatureServer
- Layer: `Johnston_County_NC_Parcels_2023` (`esriGeometryPolygon`)
- Owner: `Account_Archive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
