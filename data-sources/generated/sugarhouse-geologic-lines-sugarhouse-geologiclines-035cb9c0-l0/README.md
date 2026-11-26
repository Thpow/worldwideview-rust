# Sugarhouse Geologic Lines

WorldWideView Rust data-source package for `arcgis.035cb9c0a68e.l0`.

ArcGIS FeatureServer layer 'Sugarhouse_GeologicLines' from 'Sugarhouse Geologic Lines'. Geologic line features for the Sugarhouse area of Millcreek, Utah, including mapped faults, contacts, shorelines, and other linear geologic features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=035cb9c0a68e4b4690090a4e3fde284e
- Service: https://services9.arcgis.com/XRrSFvEwSsReIxuA/arcgis/rest/services/Sugarhouse_GeologicLines/FeatureServer
- Layer: `Sugarhouse_GeologicLines` (`esriGeometryPolyline`)
- Owner: `GISMillcreek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
