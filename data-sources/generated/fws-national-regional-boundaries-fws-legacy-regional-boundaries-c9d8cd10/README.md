# FWS National Regional Boundaries — FWS Regional Boundaries

WorldWideView Rust data-source package for `arcgis.c9d8cd103c5c.l0`.

ArcGIS FeatureServer layer 'FWS Legacy Regional Boundaries' from 'FWS National Regional Boundaries'. Boundaries of the management Regions of the U.S. Fish and Wildlife Service. The U.S. Fish and Wildlife Service is organized into eight geographic Regions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9d8cd103c5c444f9f65a1bc0dfe1b95
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/FWS_Legacy_Regional_Boundaries/FeatureServer
- Layer: `FWS Legacy Regional Boundaries` (`esriGeometryPolygon`)
- Owner: `FWSGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
