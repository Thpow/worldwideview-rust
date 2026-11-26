# Earth's Tectonic Plates — Fault Lines

WorldWideView Rust data-source package for `arcgis.f4d58de63326.l1`.

ArcGIS FeatureServer layer 'Fault_Lines' from 'Earth's Tectonic Plates'. This feature service depicts the boundaries of the Earth's tectonic plates and major fault lines and areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4d58de63326438493af19c9156ca3ec
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/EarthTectonicPlates12/FeatureServer
- Layer: `Fault_Lines` (`esriGeometryPolyline`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
