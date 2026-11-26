# Ch 2 - Map 1 - South American River Dolphin Species Distribution Range Data — Sotgui

WorldWideView Rust data-source package for `arcgis.e1161d65259d.l2`.

ArcGIS FeatureServer layer 'Sotgui_distribution_area_wgs84' from 'Ch 2 - Map 1 - South American River Dolphin Species Distribution Range Data'. These are six separate layers of dolphin distribution data used to show the distribution of different species of freshwater dolphin across the Amazon. This data was provided by the South American River Dolphin Initiative and IUCN Conservation Planning Specialist Group.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1161d65259d4658897b0b546ff9d0b3
- Service: https://services3.arcgis.com/AdYB7LvDmN7hzWUb/arcgis/rest/services/South_American_River_Dolphin_Species_Distribution_Range_Data/FeatureServer
- Layer: `Sotgui_distribution_area_wgs84` (`esriGeometryPolygon`)
- Owner: `NGS_main_natgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
