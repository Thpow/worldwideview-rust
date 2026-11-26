# Displacement Risk Outline 2020 — Displacement Risk Outline

WorldWideView Rust data-source package for `arcgis.738af6c7134b.l0`.

ArcGIS FeatureServer layer 'DisplacementRisk_Outline' from 'DisplacementRisk_Outline_2020'. One mile buffer around Project Connect Stops and Routes; clipped by 2020 Displacement Risk Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=738af6c7134b4178ae23606d086e129a
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/DisplacementRisk_Outline_2020/FeatureServer
- Layer: `DisplacementRisk_Outline` (`esriGeometryPolygon`)
- Owner: `Rachel.Tepper@austintexas.gov_austin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
