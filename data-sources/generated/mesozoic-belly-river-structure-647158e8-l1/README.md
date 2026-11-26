# Mesozoic — Belly River Structure

WorldWideView Rust data-source package for `arcgis.647158e89809.l1`.

ArcGIS FeatureServer layer 'Belly River Structure' from 'Mesozoic'. These structure, isopach and zero edge files are part of a series of stratigraphic framework maps for the Saskatchewan Phanerozoic Fluids and Petroleum Systems (SPFPS) project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=647158e898094e1680cd0a66e11c92a8
- Service: https://gis.saskatchewan.ca/egis/rest/services/Economy/Mesozoic/FeatureServer
- Layer: `Belly River Structure` (`esriGeometryPolyline`)
- Owner: `Saskatchewan.Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
