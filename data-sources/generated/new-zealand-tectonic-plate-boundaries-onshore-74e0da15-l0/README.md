# New Zealand Tectonic Plate Boundaries — Onshore

WorldWideView Rust data-source package for `arcgis.74e0da157244.l0`.

ArcGIS FeatureServer layer 'Onshore' from 'New Zealand Tectonic Plate Boundaries'. Offshore subduction zones and major onshore faults that form the boundary between the Pacific and Australian tectonic plates in the New Zealand region. Data from GNS Science Otago Geology - https://www.otago.ac.nz/geology/index.html

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74e0da157244482497a9587607e4005c
- Service: https://services1.arcgis.com/NIkwK16KnqB4PR1J/arcgis/rest/services/New_Zealand_Tectonic_Plate_Boundaries/FeatureServer
- Layer: `Onshore` (`esriGeometryPolyline`)
- Owner: `geology_otago`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
