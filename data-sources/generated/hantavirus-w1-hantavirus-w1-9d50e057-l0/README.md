# HANTAVIRUS_W1: HANTAVIRUS_W1

WorldWideView Rust data-source package for `arcgis.9d50e05788eb.l0`.

ArcGIS FeatureServer layer 'HANTAVIRUS_W1' from 'HANTAVIRUS_W1'. Tentative tracking of the Hantavirus spread. Includes confirmed deaths, cases and suspected cases. Confirmed cases are classified by reports from state and health agencies regarding positive test results. Suspected cases include actively monitored people who are either symptomatic or connected to the initial ship cluster. This includes any individu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d50e05788eb49ae94ecca9e9af2bf1d
- Service: https://services1.arcgis.com/wb4Og4gH5mvzQAIV/arcgis/rest/services/HANTAVIRUS_W1/FeatureServer
- Layer: `HANTAVIRUS_W1` (`esriGeometryPoint`)
- Owner: `Kimberly.Panozzo_GISAG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
