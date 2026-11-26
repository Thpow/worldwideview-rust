# BLM AK Conveyed Lands — BLM AK Native Allotment Conveyed Land

WorldWideView Rust data-source package for `arcgis.053b95ef4276.l0`.

ArcGIS FeatureServer layer 'BLM AK Native Allotment Conveyed Land' from 'BLM AK Conveyed Lands'. These layers depict lands conveyed within Alaska and include the following: lands conveyed to the State of Alaska, lands conveyed to ANCSA regions or villages, conveyed native allotment parcels, and lands conveyed to individuals (homesteads, homesites, etc.)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=053b95ef42764373b6b1cccf2ffb160d
- Service: https://gis.blm.gov/akarcgis/rest/services/lands/BLM_AK_Land_Status_Conveyed_Lands/FeatureServer
- Layer: `BLM AK Native Allotment Conveyed Land` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_ak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
