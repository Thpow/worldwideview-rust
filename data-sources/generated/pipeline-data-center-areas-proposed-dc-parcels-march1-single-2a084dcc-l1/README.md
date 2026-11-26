# Pipeline Data Center Areas — Proposed DC Parcels March1 Single

WorldWideView Rust data-source package for `arcgis.2a084dcc0392.l1`.

ArcGIS FeatureServer layer 'Proposed_DC_Parcels_March1_SINGLE' from 'Pipeline_Data_Center_Areas'. Parcels are used to support a variety of services including assessment, permitting, subdivision review, planning, zoning, and economic development. Parcel data were initially developed to replace existing tax maps. As a result, there are parcel polygons digitized from tax maps that do not represent land parcels but are taxable entities such as leas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a084dcc039249f286685205f1f4b33b
- Service: https://services1.arcgis.com/MxjRokvPm7bjslyR/arcgis/rest/services/Pipeline_Data_Center_Areas/FeatureServer
- Layer: `Proposed_DC_Parcels_March1_SINGLE` (`esriGeometryPolygon`)
- Owner: `Doug.Gibson@loudoun.gov_LoudounGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
