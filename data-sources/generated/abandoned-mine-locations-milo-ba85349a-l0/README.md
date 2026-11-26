# Abandoned Mine Locations — MILO

WorldWideView Rust data-source package for `arcgis.ba85349a33f9.l0`.

ArcGIS FeatureServer layer 'MILO' from 'Abandoned Mine Locations'. MILO-Release 3 is intended for use as reference material supporting local- to statewide-scale mineral resource and environmental assessments. https://www.oregongeology.org/pubs/dds/milo/milo-3/MILO-v3_GIS-bundle.zip

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba85349a33f94330985aa2897146df0a
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/MILO/FeatureServer
- Layer: `MILO` (`esriGeometryPoint`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
