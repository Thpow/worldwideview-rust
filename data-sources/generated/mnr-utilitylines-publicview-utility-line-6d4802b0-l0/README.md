# MNR Utility Lines PublicView — Utility Line

WorldWideView Rust data-source package for `arcgis.6d4802b0fb70.l0`.

ArcGIS FeatureServer layer 'Utility Line' from 'MNR_UtilityLines_PublicView'. United Counties of Stormont Dundas & Glengarry utility line location which include power (hydro) lines and oil and gas pipelines from Ontario Ministry of Natural Resources and Forestry. Last updated August 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d4802b0fb704312a9428bfef5d87570
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/MNR_UtilityLines_PublicView/FeatureServer
- Layer: `Utility Line` (`esriGeometryPolyline`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
