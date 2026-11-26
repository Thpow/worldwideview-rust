# BLM CA Range Allotments and Pastures Polygon — BLM CA Grazing Allotments

WorldWideView Rust data-source package for `arcgis.881ada647f15.l0`.

ArcGIS FeatureServer layer 'BLM CA Grazing Allotments' from 'BLM CA Range Allotments and Pastures Polygon'. The purpose of this polygon feature class is to show BLM CA Grazing Allotments and Pastures, which are areas of land designated and managed for grazing of livestock. It may include private, state, and public lands under the jurisdiction of the Bureau of Land Management and/or other federal agencies. An allotment is derived from its pastures, where 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=881ada647f154e8da4c3e786bfec8c9e
- Service: https://gis.blm.gov/caarcgis/rest/services/Grazing/BLM_CA_Range_Allotments_and_Pastures/FeatureServer
- Layer: `BLM CA Grazing Allotments` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
