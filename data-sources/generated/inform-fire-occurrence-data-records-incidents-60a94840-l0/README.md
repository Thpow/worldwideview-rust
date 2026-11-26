# InFORM Fire Occurrence Data Records — Incidents

WorldWideView Rust data-source package for `arcgis.60a94840152b.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'InFORM Fire Occurrence Data Records'. This dataset represents the Fire Occurrence Data Record (FODR) produced by the Interagency Fire Occurrence Reporting Modules (InFORM) Application. The FODR is the authoritative fire occurrence data set for the five major federal fire management agencies and some state agencies. The FODR also includes records that are bulk uploaded by state agencies

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60a94840152b4a89bec467a9f052f135
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/InFORM_FireOccurrence_Public/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `InFORM.Fuels_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
