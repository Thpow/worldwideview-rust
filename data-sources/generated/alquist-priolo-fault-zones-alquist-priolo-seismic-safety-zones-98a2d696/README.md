# Alquist Priolo Fault Zones — Alquist Priolo Seismic Safety Zones

WorldWideView Rust data-source package for `arcgis.98a2d696c307.l0`.

ArcGIS FeatureServer layer 'Alquist Priolo Seismic Safety Zones' from 'Alquist Priolo Fault Zones'. This service contains the Alquist-Priolo Seismic Hazard Zones as published by the State Of California, California Geological Survey. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98a2d696c307474180758d3f313ca065
- Service: https://services.arcgis.com/aA3snZwJfFkVyDuP/arcgis/rest/services/Alquist_Priolo_EQ_Fault_Zones/FeatureServer
- Layer: `Alquist Priolo Seismic Safety Zones` (`esriGeometryPolygon`)
- Owner: `County_Of_San_Bernardino`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
