# Hail Size and Probability — Severe Hail Path

WorldWideView Rust data-source package for `arcgis.5033299c8de6.l0`.

ArcGIS FeatureServer layer 'Severe Hail Path' from 'Hail Size and Probability'. The maximum hail size and hail probability over the last 3 and 24 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5033299c8de64b09b499bfed5071235e
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/Severe_Hail_Path/FeatureServer
- Layer: `Severe Hail Path` (`esriGeometryPolygon`)
- Owner: `baron.marketing`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
