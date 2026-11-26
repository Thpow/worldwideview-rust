# BLM NM Grazing Allotments — Grazing Allotment Boundaries

WorldWideView Rust data-source package for `arcgis.f7702d38445b.l0`.

ArcGIS FeatureServer layer 'Grazing Allotment Boundaries' from 'BLM NM Grazing Allotments'. The purpose of this polygon feature class is to show BLM Grazing Allotments, which are areas of land designated and managed for grazing of livestock. It may include private, state, and public lands under the jurisdiction of the Bureau of Land Management and/or other federal agencies. An allotment is derived from its pastures, where the grazing of l

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7702d38445b4b4ab3dea8022f7537f5
- Service: https://gis.blm.gov/nmarcgis/rest/services/Range/BLM_NM_Grazing_Allotments/FeatureServer
- Layer: `Grazing Allotment Boundaries` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_nm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
