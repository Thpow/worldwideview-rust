# Devonian — Upper Bakken Structure

WorldWideView Rust data-source package for `arcgis.bc70839a29e2.l1`.

ArcGIS FeatureServer layer 'Upper Bakken Structure' from 'Devonian'. These structure, isopach and zero edge files are part of a series of stratigraphic framework maps for the Saskatchewan Phanerozoic Fluids and Petroleum Systems (SPFPS) project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc70839a29e24672881fe0aab5d1c78e
- Service: https://gis.saskatchewan.ca/egis/rest/services/Economy/Devonian/FeatureServer
- Layer: `Upper Bakken Structure` (`esriGeometryPolyline`)
- Owner: `Saskatchewan.Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
