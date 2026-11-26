# Military Operations — Restricted Operation Zone

WorldWideView Rust data-source package for `arcgis.21fcbc2cb1f9.l0`.

ArcGIS FeatureServer layer 'Restricted Operation Zone' from 'Military Operations'. Military ranges, operating areas, and restricted operating zones in Putnam County, FL

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21fcbc2cb1f94ee6a96f6d478585c035
- Service: https://gis.putnam-fl.com/arcserver/rest/services/Hosted/Military_Operations/FeatureServer
- Layer: `Restricted Operation Zone` (`esriGeometryPolygon`)
- Owner: `brooke.tillis_PCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
