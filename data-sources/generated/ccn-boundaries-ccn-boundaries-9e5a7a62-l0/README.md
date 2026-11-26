# CCN Boundaries

WorldWideView Rust data-source package for `arcgis.9e5a7a62ea1c.l0`.

ArcGIS FeatureServer layer 'CCN_Boundaries' from 'CCN_Boundaries'. This dataset is used by PUCT's Water Utility Regulation Division to maintain a current spatial inventory of all CCNs. This information is used by state and local governmental agencies, water and sewer utility service purveyors, and the public. This layer shows the official water CCN service areas that have been designated by the PUCT. All CCNs go t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e5a7a62ea1c425e8dd4b172d6456a4c
- Service: https://services1.arcgis.com/BqVKz0o32DERqyE4/arcgis/rest/services/CCN_Boundaries/FeatureServer
- Layer: `CCN_Boundaries` (`esriGeometryPolygon`)
- Owner: `WallerCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
