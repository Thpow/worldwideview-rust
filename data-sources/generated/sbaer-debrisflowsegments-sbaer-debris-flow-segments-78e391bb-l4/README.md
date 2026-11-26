# SBAER debris flow segments

WorldWideView Rust data-source package for `arcgis.78e391bb1eca.l4`.

ArcGIS FeatureServer layer 'SBAER_debris_flow_segments' from 'SBAER_debrisflowsegments'. Segments developed as part of the debris flow emergency assessment for State-BAER in 2026. The USGS models post-fire debris flow hazards using soil burn severity and terrain data (King and others, 2025). The results are available on a USGS dashboard and used in our assessments. The model outputs debris flow probability, volume, and combined relativ

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78e391bb1eca4ba387ad7e6a5052b5c1
- Service: https://services.arcgis.com/4x406oNViizbGo13/arcgis/rest/services/SBAER_debrisflowsegments/FeatureServer
- Layer: `SBAER_debris_flow_segments` (`esriGeometryPolyline`)
- Owner: `ana.barros@dnr.wa.gov_wadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
