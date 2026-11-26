# ByRight Data Center Parcels

WorldWideView Rust data-source package for `arcgis.1b9148edf8c1.l0`.

ArcGIS FeatureServer layer 'ByRight_Data_Center_Parcels' from 'ByRight_Data_Center_Parcels'. Parcels are used to support a variety of services including assessment, permitting, subdivision review, planning, zoning, and economic development. Parcel data were initially developed to replace existing tax maps. As a result, there are parcel polygons digitized from tax maps that do not represent land parcels but are taxable entities such as leas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b9148edf8c149cf8628a8cc54ddd604
- Service: https://services1.arcgis.com/MxjRokvPm7bjslyR/arcgis/rest/services/ByRight_Data_Center_Parcels/FeatureServer
- Layer: `ByRight_Data_Center_Parcels` (`esriGeometryPolygon`)
- Owner: `Doug.Gibson@loudoun.gov_LoudounGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
