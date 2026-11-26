# SBAER debris flow basins

WorldWideView Rust data-source package for `arcgis.ec379c19831a.l1`.

ArcGIS FeatureServer layer 'SBAER_debris_flow_basins' from 'SBAER_debrisflowbasins'. Basin polygons developed as part of the debris flow emergency assessment for State-BAER in 2026. The USGS models post-fire debris flow hazards using soil burn severity and terrain data (King and others, 2025). The results are available on a USGS dashboard and used in our assessments. The model outputs debris flow probability, volume, and combined r

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec379c19831a4c61b4317a4a5f97d6cc
- Service: https://services.arcgis.com/4x406oNViizbGo13/arcgis/rest/services/SBAER_debrisflowbasins/FeatureServer
- Layer: `SBAER_debris_flow_basins` (`esriGeometryPolygon`)
- Owner: `ana.barros@dnr.wa.gov_wadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
