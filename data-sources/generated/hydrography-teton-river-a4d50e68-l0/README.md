# Hydrography — Teton River

WorldWideView Rust data-source package for `arcgis.a4d50e68ac3a.l0`.

ArcGIS FeatureServer layer 'Teton River' from 'HYDROGRAPHY'. Teton County, Idaho Hydrography (including, rivers, streams, canals, lakes, wetlands, irrigation company jurisdictions, and an approximate depiction of the 100-yr floodplain, digitized from scanned, georeferenced FEMA FIRM maps--not for regulatory use).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4d50e68ac3a4a8db36de2044d33169d
- Service: https://services1.arcgis.com/as6biEYkl7PaUM4Y/arcgis/rest/services/HYDROGRAPHY/FeatureServer
- Layer: `Teton River` (`esriGeometryPolyline`)
- Owner: `robcmarin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
