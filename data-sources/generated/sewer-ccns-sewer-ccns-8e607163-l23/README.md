# Sewer CCNs

WorldWideView Rust data-source package for `arcgis.8e607163d5cf.l23`.

ArcGIS FeatureServer layer 'Sewer CCNs' from 'Sewer CCNs'. This dataset is used by PUCT's Water Utility Regulation Division to maintain a current spatial inventory of all CCNs. This information is used by state and local governmental agencies, water and sewer utility service purveyors, and the public. This layer shows the official sewer CCN service areas that have been designated by the PUCT. All CCNs go t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e607163d5cf4a319756f4e6c8bd2cc4
- Service: https://services8.arcgis.com/qwMz1Ra8Qny9RDxC/arcgis/rest/services/Sewer_CCNs/FeatureServer
- Layer: `Sewer CCNs` (`esriGeometryPolygon`)
- Owner: `PD_libertyhill`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
