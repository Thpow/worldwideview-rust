# Boundary - Municipalities (OES Symbology) — JUR Municipal

WorldWideView Rust data-source package for `arcgis.bf3b672858b1.l0`.

ArcGIS FeatureServer layer 'JUR_MUNICIPAL' from 'Boundary - Municipalities (OES Symbology)'. Available via the County Portal. This layer is used as an overlay to locate and identify municipal jurisdictions for parcels, roads, addresses, and other data layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf3b672858b14360b0b15f4daf81fd2d
- Service: https://gis-public.sandiegocounty.gov/arcgis/rest/services/sdep_warehouse/JUR_MUNICIPAL/FeatureServer
- Layer: `JUR_MUNICIPAL` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
