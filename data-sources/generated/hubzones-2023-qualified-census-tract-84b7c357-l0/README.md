# HUBZones 2023 — Qualified Census Tract

WorldWideView Rust data-source package for `arcgis.84b7c35709c0.l0`.

ArcGIS FeatureServer layer 'Qualified_Census_Tract' from 'HUBZones 2023'. The HUBZone program fuels small business growth in historically underutilized business zones with a goal of awarding at least 3% of federal contract dollars to HUBZone-certified companies each year. https://www.sba.gov/federal-contracting/contracting-assistance-programs/hubzone-program 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84b7c35709c046579422194e733224bd
- Service: https://services6.arcgis.com/BAJNi3EgCdtQ1BCG/arcgis/rest/services/HUB_Zone_2023/FeatureServer
- Layer: `Qualified_Census_Tract` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
