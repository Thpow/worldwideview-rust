# FIRM Flood Zones — FIRM

WorldWideView Rust data-source package for `arcgis.f059922d660b.l0`.

ArcGIS FeatureServer layer 'FIRM' from 'FIRM Flood Zones'. FEMA Flood Insurance Rate Map (FIRM) Flood Zones in unincorporated Lee County, Florida modified to include areas covered by Letters of Map Change (LOMC)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f059922d660b4308a0e3aef3ace1f355
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/FIRM/FeatureServer
- Layer: `FIRM` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
