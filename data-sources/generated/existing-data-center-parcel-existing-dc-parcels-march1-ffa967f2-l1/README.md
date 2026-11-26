# Existing Data Center Parcel — Existing DC Parcels March1

WorldWideView Rust data-source package for `arcgis.ffa967f21077.l1`.

ArcGIS FeatureServer layer 'Existing_DC_Parcels_March1' from 'Existing_Data_Center_Parcel'. Parcels are used to support a variety of services including assessment, permitting, subdivision review, planning, zoning, and economic development. Parcel data were initially developed to replace existing tax maps. As a result, there are parcel polygons digitized from tax maps that do not represent land parcels but are taxable entities such as leas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ffa967f21077455eaade4f258e3f5326
- Service: https://services1.arcgis.com/MxjRokvPm7bjslyR/arcgis/rest/services/Existing_Data_Center_Parcel/FeatureServer
- Layer: `Existing_DC_Parcels_March1` (`esriGeometryPolygon`)
- Owner: `Doug.Gibson@loudoun.gov_LoudounGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
