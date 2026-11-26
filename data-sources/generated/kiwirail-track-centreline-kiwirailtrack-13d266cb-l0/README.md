# KiwiRail Track Centreline — Kiwi Rail Track

WorldWideView Rust data-source package for `arcgis.13d266cb6dd1.l0`.

ArcGIS FeatureServer layer 'KiwiRailTrack' from 'KiwiRail Track Centreline'. The purpose of this dataset is to provide the centreline of the railway track, each polyline segment representing a KiwiRail (New Zealand) asset record.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13d266cb6dd141879daa76d993e2b0cc
- Service: https://services6.arcgis.com/eqX2HMCD3H8MUs6Q/arcgis/rest/services/KiwiRailTrack/FeatureServer
- Layer: `KiwiRailTrack` (`esriGeometryPolyline`)
- Owner: `gis.support@kiwirail.co.nz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
