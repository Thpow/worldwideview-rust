# Coastal Virginia Sea Level Rise and Flooding Layers (NOAA Int-High Scenario 2017) — Flooded

WorldWideView Rust data-source package for `arcgis.ece801f239cb.l4`.

ArcGIS FeatureServer layer 'Flooded Streets (2060)' from 'Coastal Virginia Sea Level Rise and Flooding Layers (NOAA Int-High Scenario 2017)'. Layers represents inundation in the years 2040,2060,2080 caused by sea level rise (NOAA Int-high scenario) and both "minor" (recurrent tidal nuisance) and "moderate" flood events (defined by NOAA Technical Report NOS CO-OPS 086, 2016).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ece801f239cb425196054ebf55973e8d
- Service: https://services.arcgis.com/2DbqGRRQS9wbBetw/arcgis/rest/services/SLR/FeatureServer
- Layer: `Flooded Streets (2060)` (`esriGeometryPolyline`)
- Owner: `bsteiner@odu.edu_ODU_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
