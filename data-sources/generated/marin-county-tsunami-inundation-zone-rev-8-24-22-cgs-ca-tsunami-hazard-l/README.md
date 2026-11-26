# Marin County Tsunami Inundation Zone - rev 8/24/22 — CGS CA Tsunami Hazard Line Marin County

WorldWideView Rust data-source package for `arcgis.5e021708501e.l0`.

ArcGIS FeatureServer layer 'CGS_CA_Tsunami_Hazard_Line_Marin_County' from 'Marin County Tsunami Inundation Zone - rev 8/24/22'. Marin tsunami shape file, released 8/24/22. This is sourced from the CalOES Seismic Hazards Branch - Earthquake and Tsunami Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e021708501e43119c49d4c3eeb6fe7c
- Service: https://services6.arcgis.com/T8eS7sop5hLmgRRH/arcgis/rest/services/Marin_County_Tsunami/FeatureServer
- Layer: `CGS_CA_Tsunami_Hazard_Line_Marin_County` (`esriGeometryPolyline`)
- Owner: `OEM_MarinCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
